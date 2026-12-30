use std::any::{Any, TypeId};
use std::cell::Cell;
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::Poll;
use std::time::Duration;

use gpui_query::{
    CachePolicy, Fetched, NetworkMode, QueryBeginResult, QueryError, QueryFetchMode, QueryKey,
    QueryResource, QueryStatus, RefetchTrigger, RequestId, RequestPolicy, RetryPolicy,
};
use nsh_core::JsonValue;
use nsh_core::element::{create_root, set_interval, set_timeout};
use nsh_core::prelude::*;

use crate::client::{AnyEntry, QueryClient, QueryState, query_client};
use crate::diagnostics::QueryDiagnostic;
use crate::managers::{focus_manager, online_manager, wait_online};
use crate::now_ms;
use crate::options::{
    DataEqual, Persister, QueryConfig, QueryContext, QueryOptions, RetryDelay, RetryIf,
};
use crate::status::{FetchStatus, Outcome, Status};
use crate::tracked::Tracked;

pub(crate) type Fetcher<T, E> =
    Rc<dyn Fn(QueryContext) -> Pin<Box<dyn Future<Output = Result<Fetched<T>, E>>>>>;

pub(crate) fn plain_fetcher<T, E, F, Fut>(fetcher: F) -> Fetcher<T, E>
where
    T: 'static,
    E: 'static,
    F: Fn(QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    Rc::new(move |context| {
        let future = fetcher(context);
        Box::pin(async move { future.await.map(Fetched::new) })
    })
}

pub(crate) fn policy_fetcher<T, E, F, Fut>(fetcher: F) -> Fetcher<T, E>
where
    T: 'static,
    E: 'static,
    F: Fn(QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<Fetched<T>, E>> + 'static,
{
    Rc::new(move |context| Box::pin(fetcher(context)))
}

static NEXT_UID: AtomicU64 = AtomicU64::new(1);

pub(crate) struct Meta<E> {
    pub(crate) outcome: Outcome,
    pub(crate) fetching: bool,
    pub(crate) paused: bool,
    pub(crate) invalidated: bool,
    pub(crate) data_updated_at: u64,
    pub(crate) error_updated_at: u64,
    pub(crate) data_update_count: u32,
    pub(crate) error_update_count: u32,
    pub(crate) failure_count: u32,
    pub(crate) failure_reason: Option<E>,
    pub(crate) data_version: u64,
    error: Option<E>,
    revert: Option<(Outcome, Option<E>)>,
    cancelled: bool,
}

impl<E> Default for Meta<E> {
    fn default() -> Self {
        Self {
            outcome: Outcome::Pending,
            fetching: false,
            paused: false,
            invalidated: false,
            data_updated_at: 0,
            error_updated_at: 0,
            data_update_count: 0,
            error_update_count: 0,
            failure_count: 0,
            failure_reason: None,
            data_version: 0,
            error: None,
            revert: None,
            cancelled: false,
        }
    }
}

impl<E> Meta<E> {
    fn begin(&mut self, has_data: bool) {
        if !has_data && !self.fetching {
            self.revert = Some((self.outcome, self.error.take()));
            self.outcome = Outcome::Pending;
        }
        self.fetching = true;
        self.cancelled = false;
        self.failure_count = 0;
        self.failure_reason = None;
    }

    fn stop(&mut self) {
        self.cancelled |= self.fetching;
        self.fetching = false;
        self.paused = false;
        if let Some((outcome, error)) = self.revert.take() {
            self.outcome = outcome;
            self.error = error;
        }
    }

    fn succeed(&mut self) {
        self.fetching = false;
        self.revert = None;
        self.error = None;
        self.outcome = Outcome::Success;
    }
}

struct Shared<T: 'static, E: 'static> {
    fetcher: Option<Fetcher<T, E>>,
    retry: RetryPolicy,
    retry_if: Option<RetryIf<E>>,
    retry_delay: Option<RetryDelay<E>>,
    network: NetworkMode,
    reconnect: RefetchTrigger,
    persist: Option<Persister<T>>,
    equal: Option<DataEqual<T>>,
    gc: Duration,
    meta: Option<JsonValue>,
    observers: usize,
    holders: usize,
    enabled_observers: usize,
    server_policy: bool,
    gc_timer: Option<Spawned<()>>,
    running: Option<Spawned<()>>,
    waiters: Vec<std::task::Waker>,
}

impl<T: 'static, E: 'static> Shared<T, E> {
    fn from_config(config: &QueryConfig<T, E>) -> Self {
        Self {
            fetcher: None,
            retry: config.options.retry.clone(),
            retry_if: config.retry_if.clone(),
            retry_delay: config.retry_delay.clone(),
            network: config.options.network_mode,
            reconnect: config.options.refetch_on_reconnect,
            persist: config.persist,
            equal: config.equal.clone(),
            gc: config.options.gc,
            meta: config.options.meta.clone(),
            observers: 0,
            holders: 0,
            enabled_observers: 0,
            server_policy: false,
            gc_timer: None,
            running: None,
            waiters: Vec::new(),
        }
    }
}

pub(crate) struct Entry<T: 'static, E: 'static> {
    uid: u64,
    resource: Tracked<QueryResource<T, ()>>,
    meta: Tracked<Meta<E>>,
    fields: Fields,
    shared: Stored<Shared<T, E>>,
    owner: Owner,
}

#[derive(Clone, Copy)]
pub(crate) struct Fields {
    pub(crate) data_version: Memo<u64>,
    pub(crate) has_data: Memo<bool>,
    pub(crate) outcome: Memo<Outcome>,
    pub(crate) fetching: Memo<bool>,
    pub(crate) paused: Memo<bool>,
    pub(crate) failures: Memo<u32>,
    pub(crate) error_key: Memo<(bool, u32)>,
    pub(crate) data_at: Memo<u64>,
    pub(crate) error_at: Memo<u64>,
    pub(crate) data_count: Memo<u32>,
    pub(crate) error_count: Memo<u32>,
    pub(crate) invalidated: Memo<bool>,
    pub(crate) core_status: Memo<gpui_query::QueryStatus>,
    pub(crate) retries: Memo<u32>,
    pub(crate) last_updated: Memo<Option<u64>>,
}

impl Fields {
    fn new<T: 'static, E: 'static>(
        resource: Tracked<QueryResource<T, ()>>,
        meta: Tracked<Meta<E>>,
    ) -> Self {
        Self {
            data_version: computed(move || meta.with(|m| m.data_version)),
            has_data: computed(move || resource.with(|r| r.has_data())),
            outcome: computed(move || meta.with(|m| m.outcome)),
            fetching: computed(move || meta.with(|m| m.fetching)),
            paused: computed(move || meta.with(|m| m.paused)),
            failures: computed(move || meta.with(|m| m.failure_count)),
            error_key: computed(move || meta.with(|m| (m.error.is_some(), m.error_update_count))),
            data_at: computed(move || meta.with(|m| m.data_updated_at)),
            error_at: computed(move || meta.with(|m| m.error_updated_at)),
            data_count: computed(move || meta.with(|m| m.data_update_count)),
            error_count: computed(move || meta.with(|m| m.error_update_count)),
            invalidated: computed(move || meta.with(|m| m.invalidated)),
            core_status: computed(move || resource.with(|r| r.status())),
            retries: computed(move || resource.with(|r| r.retry_count())),
            last_updated: computed(move || resource.with(|r| r.last_updated_at_ms())),
        }
    }
}

impl<T, E> Clone for Entry<T, E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, E> Copy for Entry<T, E> {}

impl<T: 'static, E: 'static> AnyEntry for Entry<T, E> {
    fn uid(&self) -> u64 {
        self.uid
    }

    fn state(&self) -> QueryState {
        let now = now_ms();
        let fresh = self.resource.with_untracked(|r| r.is_cache_fresh(now));
        let has_data = self.resource.with_untracked(|r| r.has_data());
        let key = self.resource.with_untracked(|r| r.key().clone());
        let m = self.meta.with_untracked(|m| {
            (
                m.outcome,
                m.fetching,
                m.paused,
                m.invalidated,
                m.data_updated_at,
                m.error_updated_at,
                m.data_update_count,
                m.error_update_count,
                m.failure_count,
            )
        });
        let (outcome, fetching, paused, invalidated, data_at, error_at, data_n, error_n, failures) =
            m;
        QueryState {
            key,
            status: outcome.status(),
            fetch_status: fetch_status_of(fetching, paused),
            data_updated_at: data_at,
            error_updated_at: error_at,
            data_update_count: data_n,
            error_update_count: error_n,
            failure_count: failures,
            is_invalidated: invalidated,
            is_stale: !fresh,
            observers: self.shared.with(|s| s.observers),
            has_data,
        }
    }

    fn invalidate(&self) {
        self.resource.update(QueryResource::invalidate);
        self.meta.update(|m| m.invalidated = true);
        query_client().touch();
        if self.shared.with(|s| s.observers) > 0 && self.is_enabled() {
            self.reload();
        }
    }

    fn cancel(&self) {
        (*self).cancel_inner();
    }

    fn reset(&self) {
        self.cancel_inner();
        self.resource.update(QueryResource::reset);
        self.meta.update(|m| {
            let version = m.data_version;
            *m = Meta::default();
            m.data_version = version + 1;
        });
        query_client().touch();
        if self.shared.with(|s| s.observers) > 0 && self.is_enabled() {
            self.fetch(QueryFetchMode::Force);
        }
    }

    fn refetch(&self) {
        if self.is_enabled() {
            self.fetch(QueryFetchMode::Force);
        }
    }

    fn dispose(&self) {
        self.owner.dispose();
    }

    fn is_held(&self) -> bool {
        self.shared.with(|s| s.observers > 0 || s.holders > 0)
    }

    fn diagnostic(&self, now: u64) -> QueryDiagnostic {
        let status = self.core_status();
        self.resource.with_untracked(|r| QueryDiagnostic {
            key: r.key().to_path(),
            status,
            cache_policy: r.cache_policy().label(),
            cache_age_ms: r.cache_age_ms(now),
            cache_hits: r.cache_hits(),
            retry_count: r.retry_count(),
        })
    }

    fn dehydrate(&self) -> Option<(JsonValue, u64)> {
        let persist = self.shared.with(|s| s.persist)?;
        let value = self
            .resource
            .with_untracked(|r| r.data().and_then(|d| (persist.ser)(d)))?;
        Some((value, self.meta.with_untracked(|m| m.data_updated_at)))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub(crate) fn settled_status(core: QueryStatus, fetching: bool, outcome: Outcome) -> QueryStatus {
    let loading = matches!(
        core,
        QueryStatus::LoadingEmpty | QueryStatus::LoadingWithData
    );
    if fetching || !loading {
        return core;
    }
    match outcome {
        Outcome::Pending => QueryStatus::Idle,
        Outcome::Success => QueryStatus::Success,
        Outcome::Error => QueryStatus::Failure,
    }
}

fn fetch_status_of(fetching: bool, paused: bool) -> FetchStatus {
    match (fetching, paused) {
        (true, true) => FetchStatus::Paused,
        (true, false) => FetchStatus::Fetching,
        _ => FetchStatus::Idle,
    }
}

impl<T: 'static, E: 'static> Entry<T, E> {
    fn id(key: &QueryKey) -> (TypeId, QueryKey) {
        (TypeId::of::<(T, E)>(), key.clone())
    }

    pub(crate) fn find(client: &QueryClient, key: &QueryKey) -> Option<Self> {
        client.lookup::<Self>(&Self::id(key))
    }

    pub(crate) fn get_or_create(
        client: &QueryClient,
        key: &QueryKey,
        config: &QueryConfig<T, E>,
    ) -> Self {
        if let Some(entry) = Self::find(client, key) {
            entry.configure(config);
            return entry;
        }
        let uid = NEXT_UID.fetch_add(1, Ordering::Relaxed);
        let (owner, entry) = create_root(|| {
            let mut resource = QueryResource::<T, ()>::new(
                key.clone(),
                config.options.cache,
                config.options.request,
            );
            resource.set_retry_policy(config.options.retry.clone());
            let resource = Tracked::new(resource);
            let meta = Tracked::new(Meta::default());
            Entry {
                uid,
                resource,
                meta,
                fields: Fields::new(resource, meta),
                shared: stored(Shared::from_config(config)),
                owner: Owner::current(),
            }
        });
        let entry = Entry { owner, ..entry };
        client.insert(Self::id(key), Rc::new(entry));
        entry.settle();
        entry.owner.run(|| entry.install_reconnect());

        let hydrated = client.take_hydrated(key);
        let restored = match (hydrated, config.persist) {
            (Some((value, at)), Some(persist)) => (persist.de)(value).map(|data| (data, at)),
            _ => None,
        };
        if let Some((data, at)) = restored {
            entry.write_at(data, at, false);
        } else if let Some(initial) = &config.initial_data {
            let at = config
                .options
                .initial_data_updated_at
                .unwrap_or_else(now_ms);
            entry.write_at(initial(), at, false);
        }
        entry
    }

    fn configure(&self, config: &QueryConfig<T, E>) {
        self.shared.with(|s| {
            // Mirrors SET_RETRY, SET_GC, SET_REFETCH_ON_RECONNECT, SET_NETWORK_MODE in options.rs.
            if config.options.set & (1 << 1) != 0 {
                s.retry = config.options.retry.clone();
            }
            if config.retry_if.is_some() {
                s.retry_if = config.retry_if.clone();
            }
            if config.retry_delay.is_some() {
                s.retry_delay = config.retry_delay.clone();
            }
            if config.options.set & (1 << 11) != 0 {
                s.network = config.options.network_mode;
            }
            if config.options.set & (1 << 9) != 0 {
                s.reconnect = config.options.refetch_on_reconnect;
            }
            if config.persist.is_some() {
                s.persist = config.persist;
            }
            if config.equal.is_some() {
                s.equal = config.equal.clone();
            }
            if config.options.set & (1 << 3) != 0 {
                s.gc = config.options.gc;
            }
            if config.options.meta.is_some() {
                s.meta = config.options.meta.clone();
            }
        });
    }

    fn core_status(&self) -> QueryStatus {
        let (fetching, outcome) = self.meta.with_untracked(|m| (m.fetching, m.outcome));
        settled_status(
            self.resource.with_untracked(|r| r.status()),
            fetching,
            outcome,
        )
    }

    fn is_stale_for(&self, stale: CachePolicy) -> bool {
        let now = now_ms();
        let server = self.shared.with(|s| s.server_policy);
        self.meta.with_untracked(|m| m.invalidated)
            || self.resource.with_untracked(|r| {
                if server {
                    !r.is_cache_fresh(now)
                } else {
                    !r.has_data() || r.cache_age_ms(now).is_none_or(|age| !stale.is_fresh(age))
                }
            })
    }

    fn stale_mode(&self, stale: CachePolicy) -> Option<QueryFetchMode> {
        self.is_stale_for(stale).then_some(QueryFetchMode::Force)
    }

    pub(crate) fn set_fetcher(&self, fetcher: Fetcher<T, E>) {
        self.shared.with(|s| s.fetcher = Some(fetcher));
    }

    pub(crate) fn update_enabled(&self, prev: Option<bool>, next: Option<bool>) {
        self.shared.with(|s| {
            if prev == Some(true) {
                s.enabled_observers = s.enabled_observers.saturating_sub(1);
            }
            if next == Some(true) {
                s.enabled_observers += 1;
            }
        });
    }

    pub(crate) fn is_enabled(&self) -> bool {
        self.shared
            .with(|s| s.observers == 0 || s.enabled_observers > 0)
    }

    pub(crate) fn data_untracked(&self) -> Option<T>
    where
        T: Clone,
    {
        self.resource.with_untracked(|r| r.data().cloned())
    }

    pub(crate) fn with_data<R>(&self, f: impl FnOnce(&T) -> R) -> Option<R> {
        self.fields.data_version.get();
        self.resource.with_untracked(|r| r.data().map(f))
    }

    pub(crate) fn write(&self, data: T, at: u64, counted: bool) {
        self.write_at(data, at, counted);
    }

    fn write_at(&self, data: T, at: u64, counted: bool) {
        self.resource.update(|r| {
            let policy = r.request_policy();
            r.set_request_policy(RequestPolicy::LatestWins);
            if let QueryBeginResult::Started { request_id, .. } =
                r.begin_request_with_id(None, at, QueryFetchMode::Force)
            {
                r.reset_retry_count();
                r.complete_current_success(request_id, data, at);
            }
            r.set_request_policy(policy);
        });
        self.meta.update(|m| {
            m.succeed();
            m.paused = false;
            m.data_updated_at = at;
            m.failure_count = 0;
            m.failure_reason = None;
            m.invalidated = false;
            m.data_version += 1;
            if counted {
                m.data_update_count += 1;
            }
        });
        self.wake_waiters();
        query_client().touch();
    }

    pub(crate) fn update_data(&self, updater: impl FnOnce(Option<&T>) -> Option<T>) -> bool {
        let next = self.resource.with_untracked(|r| updater(r.data()));
        match next {
            Some(data) => {
                self.write(data, now_ms(), true);
                true
            }
            None => false,
        }
    }

    fn observe(&self) {
        let timer = self.shared.with(|s| {
            s.observers += 1;
            s.gc_timer.take()
        });
        if let Some(timer) = timer {
            timer.cancel();
        }
        query_client().touch();
    }

    fn release(&self) {
        self.shared
            .with(|s| s.observers = s.observers.saturating_sub(1));
        query_client().touch();
        self.settle();
    }

    fn hold(&self) {
        self.shared.with(|s| s.holders += 1);
        self.settle();
    }

    fn unhold(&self) {
        self.shared
            .with(|s| s.holders = s.holders.saturating_sub(1));
        self.settle();
    }

    fn settle(&self) {
        let (observers, held, gc) = self.shared.with(|s| (s.observers, s.holders, s.gc));
        if observers > 0 {
            return;
        }
        if !query_client().is_registered(self.uid) {
            if held == 0 {
                self.owner.dispose();
            }
            return;
        }
        let entry = *self;
        let id = Self::id(&entry.key());
        let uid = self.uid;
        let timer = self.owner.run(|| {
            set_timeout(gc, move || {
                query_client().evict_uid(&id, uid);
            })
        });
        let previous = self.shared.with(|s| s.gc_timer.replace(timer));
        if let Some(previous) = previous {
            previous.cancel();
        }
    }

    fn key(&self) -> QueryKey {
        self.resource.with_untracked(|r| r.key().clone())
    }

    fn install_reconnect(self) {
        let was = stored(online_manager().is_online());
        effect(move || {
            let now = online_manager().is_online();
            let before = was.replace(now);
            if now && !before && self.shared.with(|s| s.observers) == 0 {
                untracked(|| match self.shared.with(|s| s.reconnect) {
                    RefetchTrigger::Always => self.fetch(QueryFetchMode::Force),
                    RefetchTrigger::IfStale => self.fetch(QueryFetchMode::Normal),
                    RefetchTrigger::Never => {}
                });
            }
        });
    }

    pub(crate) fn fetch(&self, mode: QueryFetchMode) {
        self.fetch_with(mode, None, false);
    }

    pub(crate) fn fetch_for_call(
        &self,
        fetcher: Fetcher<T, E>,
        single_attempt: bool,
        stale: Option<CachePolicy>,
    ) {
        let observed = self.shared.with(|s| s.observers > 0);
        let own = if observed {
            Some(fetcher)
        } else {
            self.set_fetcher(fetcher);
            None
        };
        let has_data = self.resource.with_untracked(|r| r.has_data());
        let mode = match stale.filter(|_| has_data) {
            Some(stale) => self.stale_mode(stale),
            None => Some(QueryFetchMode::Normal),
        };
        if let Some(mode) = mode {
            self.fetch_with(mode, own, single_attempt);
        }
    }

    fn fetch_with(&self, mode: QueryFetchMode, own: Option<Fetcher<T, E>>, single_attempt: bool) {
        if own.is_none() && !self.shared.with(|s| s.fetcher.is_some()) {
            return;
        }
        let now = now_ms();
        if mode == QueryFetchMode::Normal
            && self
                .resource
                .with_untracked(|r| r.should_short_circuit_cache(now))
        {
            return;
        }
        let mut started = None;
        self.resource.update(|r| {
            let active_before = r.active_request_id();
            started = match r.begin_request_with_id(None, now, mode) {
                QueryBeginResult::StaleCacheHit {
                    request_id,
                    replaced_request_id: None,
                    ..
                } if Some(request_id) == active_before => None,
                QueryBeginResult::Started { request_id, .. }
                | QueryBeginResult::StaleCacheHit { request_id, .. } => Some(request_id),
                QueryBeginResult::CacheHit | QueryBeginResult::IgnoredWhileLoading { .. } => None,
            };
        });
        if let Some(request_id) = started {
            let has_data = self.resource.with_untracked(|r| r.has_data());
            self.meta.update(|m| m.begin(has_data));
            query_client().touch();
            self.run(request_id, own, single_attempt);
        }
    }

    fn reload(&self) {
        let policy = self.resource.with_untracked(|r| r.request_policy());
        self.resource
            .update(|r| r.set_request_policy(RequestPolicy::LatestWins));
        self.fetch(QueryFetchMode::Force);
        self.resource.update(|r| r.set_request_policy(policy));
    }

    fn run(&self, request_id: RequestId, own: Option<Fetcher<T, E>>, single_attempt: bool) {
        let entry = *self;
        let task = self
            .owner
            .run(|| spawn(async move { entry.attempts(request_id, own, single_attempt).await }));
        let previous = self.shared.with(|s| s.running.replace(task));
        if let Some(previous) = previous {
            previous.cancel();
        }
    }

    fn is_current(&self, request_id: RequestId) -> bool {
        self.resource
            .with_untracked(|r| r.is_current_request(request_id))
    }

    fn wake_waiters(&self) {
        let waiters = self.shared.with(|s| std::mem::take(&mut s.waiters));
        for waker in waiters {
            waker.wake();
        }
    }

    pub(crate) async fn wait_idle(self) {
        poll_fn(move |cx| {
            if !self.meta.with_untracked(|m| m.fetching) {
                return Poll::Ready(());
            }
            self.shared.with(|s| s.waiters.push(cx.waker().clone()));
            Poll::Pending
        })
        .await
    }

    fn cancel_inner(&self) {
        let running = self.shared.with(|s| s.running.take());
        if let Some(task) = running {
            task.cancel();
        }
        self.resource.update(|r| {
            if let Some(signal) = r.signal() {
                signal.cancel();
            }
            if let Some(id) = r.active_request_id() {
                let _ = r.accept_current_request(id);
            }
        });
        self.meta.update(Meta::stop);
        query_client().touch();
        self.wake_waiters();
    }

    fn abandon(&self, request_id: RequestId) {
        self.resource.update(|r| {
            let _ = r.accept_current_request(request_id);
        });
        self.meta.update(Meta::stop);
        query_client().touch();
        self.wake_waiters();
    }

    fn commit(&self, request_id: RequestId, fetched: Fetched<T>, now: u64) {
        let Fetched {
            data, cache_policy, ..
        } = fetched;
        let same = self.shared.with(|s| s.equal.clone()).is_some_and(|equal| {
            self.resource
                .with_untracked(|r| r.data().is_some_and(|old| equal(old, &data)))
        });
        if cache_policy.is_some() {
            self.shared.with(|s| s.server_policy = true);
        }
        batch(|| {
            self.resource.update(|r| {
                if let Some(policy) = cache_policy {
                    r.set_cache_policy(policy);
                }
                r.reset_retry_count();
                r.complete_current_success(request_id, data, now);
            });
            self.meta.update(|m| {
                if !same {
                    m.data_version += 1;
                }
                m.succeed();
                m.data_updated_at = now;
                m.data_update_count += 1;
                m.failure_count = 0;
                m.failure_reason = None;
                m.invalidated = false;
            });
        });
        query_client().touch();
        self.wake_waiters();
    }

    async fn attempts(
        self,
        request_id: RequestId,
        own: Option<Fetcher<T, E>>,
        single_attempt: bool,
    ) {
        let Some(fetcher) = own.or_else(|| self.shared.with(|s| s.fetcher.clone())) else {
            self.abandon(request_id);
            return;
        };
        let (mut retry, mut retry_if, retry_delay, network) = self.shared.with(|s| {
            (
                s.retry.clone(),
                s.retry_if.clone(),
                s.retry_delay.clone(),
                s.network,
            )
        });
        if single_attempt {
            retry = RetryPolicy::no_retries();
            retry_if = None;
        }
        loop {
            let failures = self.meta.with_untracked(|m| m.failure_count);
            let pause = !online_manager().is_online()
                && match network {
                    NetworkMode::Online => true,
                    NetworkMode::OfflineFirst => failures > 0,
                    NetworkMode::Always => false,
                };
            if pause {
                self.meta.update(|m| m.paused = true);
                query_client().touch();
                wait_online(false).await;
                self.meta.update(|m| m.paused = false);
            }
            if !self.is_current(request_id) {
                self.resource.update(QueryResource::mark_ignored_result);
                return;
            }
            let (key, signal) = self
                .resource
                .with_untracked(|r| (r.key().clone(), r.signal().cloned().unwrap_or_default()));
            let meta = self.shared.with(|s| s.meta.clone());
            let result = fetcher(QueryContext {
                key,
                signal,
                meta,
                client: query_client(),
                direction: None,
            })
            .await;
            if !self.is_current(request_id) {
                self.resource.update(QueryResource::mark_ignored_result);
                return;
            }
            match result {
                Ok(fetched) => {
                    self.commit(request_id, fetched, now_ms());
                    query_client().notify_query(&self.state(), true);
                    return;
                }
                Err(error) => {
                    self.meta.update(|m| {
                        m.failure_count += 1;
                        m.failure_reason = Some(error);
                    });
                    let count = self.meta.with_untracked(|m| m.failure_count);
                    let retry_now = self.meta.with_untracked(|m| {
                        let reason = m.failure_reason.as_ref();
                        match (&retry_if, reason) {
                            (Some(decide), Some(reason)) => decide(count - 1, reason),
                            _ => retry.should_retry(count - 1),
                        }
                    });
                    if retry_now {
                        let delay = self.meta.with_untracked(|m| {
                            match (&retry_delay, m.failure_reason.as_ref()) {
                                (Some(delay), Some(reason)) => delay(count - 1, reason),
                                _ => Duration::from_millis(retry.delay_for_attempt(count - 1)),
                            }
                        });
                        self.resource.update(QueryResource::increment_retry);
                        query_client().touch();
                        timer(delay).await;
                        continue;
                    }
                    let now = now_ms();
                    self.resource.update(|r| {
                        r.complete_current_failure(request_id, (), now);
                    });
                    self.meta.update(|m| {
                        m.error = m.failure_reason.take();
                        m.fetching = false;
                        m.revert = None;
                        m.outcome = Outcome::Error;
                        m.error_updated_at = now;
                        m.error_update_count += 1;
                    });
                    query_client().touch();
                    query_client().notify_query(&self.state(), false);
                    self.wake_waiters();
                    return;
                }
            }
        }
    }
}

/// Why a client method such as `QueryClient::fetch_query` returned no data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchQueryError<E> {
    /// The load failed with this error.
    Failed(E),
    /// The load was cancelled before it had data.
    Cancelled,
}

impl QueryClient {
    /// Returns cached data, or loads it first when it is missing or stale. A failed load is tried again 3 times by default. Prefer `query`, unless you want these retries.
    ///
    /// # Errors
    ///
    /// `FetchQueryError::Failed` with your error when the load fails, and `FetchQueryError::Cancelled` when it is cancelled.
    pub async fn fetch_query<T, E, F, Fut>(
        &self,
        key: impl Into<QueryKey>,
        options: impl Into<QueryConfig<T, E>>,
        fetcher: F,
    ) -> Result<T, FetchQueryError<E>>
    where
        T: Clone + 'static,
        E: Clone + 'static,
        F: Fn(QueryContext) -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        self.fetch_query_with(key, options, plain_fetcher(fetcher), false)
            .await
    }

    /// The same as `fetch_query` with a fetcher that returns `Fetched`, so the server can say how long data stays fresh.
    ///
    /// # Errors
    ///
    /// `FetchQueryError::Failed` with your error when the load fails, and `FetchQueryError::Cancelled` when it is cancelled.
    pub async fn fetch_query_with_policy<T, E, F, Fut>(
        &self,
        key: impl Into<QueryKey>,
        options: impl Into<QueryConfig<T, E>>,
        fetcher: F,
    ) -> Result<T, FetchQueryError<E>>
    where
        T: Clone + 'static,
        E: Clone + 'static,
        F: Fn(QueryContext) -> Fut + 'static,
        Fut: Future<Output = Result<Fetched<T>, E>> + 'static,
    {
        self.fetch_query_with(key, options, policy_fetcher(fetcher), false)
            .await
    }

    async fn fetch_query_with<T, E>(
        &self,
        key: impl Into<QueryKey>,
        options: impl Into<QueryConfig<T, E>>,
        fetcher: Fetcher<T, E>,
        single_attempt: bool,
    ) -> Result<T, FetchQueryError<E>>
    where
        T: Clone + 'static,
        E: Clone + 'static,
    {
        let key = key.into();
        let config = self.resolve_query_config::<T, E>(&key, &options.into());
        let entry = Entry::<T, E>::get_or_create(self, &key, &config);
        let stale = config.options.chosen_cache();
        entry.fetch_for_call(fetcher, single_attempt, stale);
        entry.wait_idle().await;
        settled_result(entry)
    }

    /// Returns cached data, or loads it once when it is missing or stale. Prefer it over `fetch_query` to get an error at once. It does not retry, unless the config you pass sets `retry_if` or a `retry` policy that is not the default one. Default options that set `retry` do not count.
    ///
    /// # Errors
    ///
    /// `FetchQueryError::Failed` with your error when the load fails, and `FetchQueryError::Cancelled` when it is cancelled.
    pub async fn query<T, E, F, Fut>(
        &self,
        key: impl Into<QueryKey>,
        config: impl Into<QueryConfig<T, E>>,
        fetcher: F,
    ) -> Result<T, FetchQueryError<E>>
    where
        T: Clone + 'static,
        E: Clone + 'static,
        F: Fn(QueryContext) -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        let config: QueryConfig<T, E> = config.into();
        let single_attempt =
            config.options.retry == RetryPolicy::default() && config.retry_if.is_none();
        self.fetch_query_with(key, config, plain_fetcher(fetcher), single_attempt)
            .await
    }

    /// The same as `query`, but returns only the part of the data you select.
    ///
    /// # Errors
    ///
    /// `FetchQueryError::Failed` with your error when the load fails, and `FetchQueryError::Cancelled` when it is cancelled.
    pub async fn query_selected<T, E, U, F, Fut>(
        &self,
        key: impl Into<QueryKey>,
        config: impl Into<QueryConfig<T, E>>,
        fetcher: F,
        select: impl Fn(&T) -> U,
    ) -> Result<U, FetchQueryError<E>>
    where
        T: Clone + 'static,
        E: Clone + 'static,
        F: Fn(QueryContext) -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        let data = self.query(key, config, fetcher).await?;
        Ok(select(&data))
    }

    /// Returns cached data even when it is stale, or loads it when it is missing. A failed load is tried again 3 times by default.
    ///
    /// # Errors
    ///
    /// `FetchQueryError::Failed` with your error when the load fails, and `FetchQueryError::Cancelled` when it is cancelled.
    pub async fn ensure_query_data<T, E, F, Fut>(
        &self,
        key: impl Into<QueryKey>,
        options: impl Into<QueryConfig<T, E>>,
        fetcher: F,
    ) -> Result<T, FetchQueryError<E>>
    where
        T: Clone + 'static,
        E: Clone + 'static,
        F: Fn(QueryContext) -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        let key = key.into();
        if let Some(data) = self.data::<T, E>(key.clone()) {
            return Ok(data);
        }
        self.fetch_query(key, options, fetcher).await
    }
}

fn settled_result<T: Clone + 'static, E: Clone + 'static>(
    entry: Entry<T, E>,
) -> Result<T, FetchQueryError<E>> {
    let (outcome, cancelled) = entry.meta.with_untracked(|m| (m.outcome, m.cancelled));
    match outcome {
        Outcome::Success => entry.data_untracked().ok_or(FetchQueryError::Cancelled),
        Outcome::Error if cancelled => Err(FetchQueryError::Cancelled),
        Outcome::Error => entry
            .meta
            .with_untracked(|m| m.error.clone())
            .map(FetchQueryError::Failed)
            .map_or(Err(FetchQueryError::Cancelled), Err),
        Outcome::Pending => match entry.data_untracked() {
            Some(data) => Ok(data),
            None => Err(FetchQueryError::Cancelled),
        },
    }
}

/// What the `use_query` hooks return. Call its methods inside your view, so the view updates when the data changes.
pub struct Query<T: 'static, E: 'static = QueryError> {
    current: Signal<Entry<T, E>>,
    enabled: Signal<bool>,
    placeholder: Tracked<Option<T>>,
    previous: Tracked<Option<Entry<T, E>>>,
    keep_previous: bool,
    stale: CachePolicy,
    throw: Option<fn(&E) -> String>,
}

impl<T, E> Clone for Query<T, E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, E> Copy for Query<T, E> {}

impl<T: 'static, E: 'static> Query<T, E> {
    fn entry(&self) -> Entry<T, E> {
        self.current.get()
    }

    /// Runs `f` with the data that is on screen, without copying it. The data can be a placeholder.
    ///
    /// # Panics
    ///
    /// When `throw_on_error` is on and the last load failed, or when your function reads or changes the data of the same query.
    pub fn with<R>(&self, f: impl FnOnce(Option<&T>) -> R) -> R {
        let entry = self.entry();
        if let Some(message) = self.throw {
            entry.fields.error_key.get();
            if entry.fields.outcome.get() == Outcome::Error
                && !entry.fields.fetching.get()
                && let Some(text) = entry.meta.with_untracked(|m| m.error.as_ref().map(message))
            {
                panic!("{text}");
            }
        }
        entry.fields.data_version.get();
        if entry.fields.has_data.get() {
            return entry.resource.with_untracked(|r| f(r.data()));
        }
        if entry.fields.outcome.get() != Outcome::Pending {
            return f(None);
        }
        if self.placeholder.with_untracked(|p| p.is_some()) {
            return self.placeholder.with_untracked(|p| f(p.as_ref()));
        }
        if self.keep_previous
            && let Some(prev) = self.previous.with_untracked(|p| *p)
            && prev.owner.is_live()
        {
            prev.fields.data_version.get();
            if prev.resource.with_untracked(|r| r.data().is_some()) {
                return prev.resource.with_untracked(|r| f(r.data()));
            }
        }
        f(None)
    }

    /// Returns a copy of the data that is on screen, or `None`. The data can be a placeholder.
    ///
    /// # Panics
    ///
    /// When `throw_on_error` is on and the last load failed.
    pub fn data(&self) -> Option<T>
    where
        T: Clone,
    {
        self.with(|d| d.cloned())
    }

    /// Returns the error of the last load, if it failed.
    ///
    /// # Panics
    ///
    /// When `throw_on_error` is on and the last load failed.
    pub fn error(&self) -> Option<E>
    where
        E: Clone,
    {
        let entry = self.entry();
        entry.fields.error_key.get();
        if let Some(message) = self.throw
            && entry.fields.outcome.get() == Outcome::Error
            && !entry.fields.fetching.get()
            && let Some(text) = entry.meta.with_untracked(|m| m.error.as_ref().map(message))
        {
            panic!("{text}");
        }
        entry.meta.with_untracked(|m| m.error.clone())
    }

    /// Returns the detailed `QueryStatus`. Most views need only `status_v5`.
    pub fn status(&self) -> QueryStatus {
        let fields = self.entry().fields;
        settled_status(
            fields.core_status.get(),
            fields.fetching.get(),
            fields.outcome.get(),
        )
    }

    /// Returns `Pending`, `Error`, or `Success`. It is `Success` while a placeholder shows.
    pub fn status_v5(&self) -> Status {
        if self.placeholder_active() {
            return Status::Success;
        }
        self.entry().fields.outcome.get().status()
    }

    /// Returns whether a request is running, waiting for a connection, or not running.
    pub fn fetch_status(&self) -> FetchStatus {
        let entry = self.entry();
        fetch_status_of(entry.fields.fetching.get(), entry.fields.paused.get())
    }

    /// Returns `true` while there is no data and no error.
    pub fn is_pending(&self) -> bool {
        self.status_v5() == Status::Pending
    }

    /// Returns `true` while a request runs, also in the background.
    pub fn is_fetching(&self) -> bool {
        self.fetch_status() == FetchStatus::Fetching
    }

    /// Returns `true` when there is data to show.
    pub fn is_success(&self) -> bool {
        self.status_v5() == Status::Success
    }

    /// The same as `is_error`.
    pub fn is_failure(&self) -> bool {
        self.status_v5() == Status::Error
    }

    /// Returns how many retries ran since the last successful load. A success sets it back to `0`.
    pub fn retry_count(&self) -> u32 {
        self.entry().fields.retries.get()
    }

    /// Returns when the freshness timer last started, in Unix milliseconds.
    pub fn last_updated_at_ms(&self) -> Option<u64> {
        self.entry().fields.last_updated.get()
    }

    /// Returns the current key.
    pub fn key(&self) -> QueryKey {
        self.entry().resource.with_untracked(|r| r.key().clone())
    }

    /// Returns when data was last written, in Unix milliseconds.
    pub fn data_updated_at(&self) -> u64 {
        self.entry().fields.data_at.get()
    }

    /// Returns when the last load failed, in Unix milliseconds.
    pub fn error_updated_at(&self) -> u64 {
        self.entry().fields.error_at.get()
    }

    /// Returns how many attempts of the current or last load failed.
    pub fn failure_count(&self) -> u32 {
        self.entry().fields.failures.get()
    }

    /// Returns the error of the last failed attempt, also while a retry runs.
    pub fn failure_reason(&self) -> Option<E>
    where
        E: Clone,
    {
        let entry = self.entry();
        entry.fields.failures.get();
        entry.fields.error_key.get();
        if let Some(reason) = entry.meta.with_untracked(|m| m.failure_reason.clone()) {
            return Some(reason);
        }
        entry.meta.with_untracked(|m| {
            (m.outcome == Outcome::Error)
                .then(|| m.error.clone())
                .flatten()
        })
    }

    /// Returns how many loads failed after all retries.
    pub fn error_update_count(&self) -> u32 {
        self.entry().fields.error_count.get()
    }

    /// Returns `true` after a load failed and all retries are used.
    pub fn is_error(&self) -> bool {
        self.status_v5() == Status::Error
    }

    /// Returns `true` after the first load ended, with data or with an error.
    pub fn is_fetched(&self) -> bool {
        let entry = self.entry();
        entry.fields.data_count.get() + entry.fields.error_count.get() > 0
    }

    /// The same as `is_fetched`.
    pub fn is_fetched_after_mount(&self) -> bool {
        self.is_fetched()
    }

    /// Returns `true` while the first load runs.
    pub fn is_loading(&self) -> bool {
        self.is_fetching() && self.status_v5() == Status::Pending
    }

    /// The same as `is_loading`.
    pub fn is_initial_loading(&self) -> bool {
        self.is_loading()
    }

    /// Returns `true` when a load failed and there is no data.
    pub fn is_loading_error(&self) -> bool {
        self.is_error() && !self.entry().fields.has_data.get()
    }

    /// Returns `true` when a reload failed and older data is still there.
    pub fn is_refetch_error(&self) -> bool {
        self.is_error() && self.entry().fields.has_data.get()
    }

    /// Returns `true` while a reload runs and older data or an error is still there.
    pub fn is_refetching(&self) -> bool {
        self.is_fetching() && self.status_v5() != Status::Pending
    }

    /// Returns `true` while a request waits for a connection.
    pub fn is_paused(&self) -> bool {
        self.fetch_status() == FetchStatus::Paused
    }

    /// Returns `true` while the view shows a placeholder or the data of the last key.
    pub fn is_placeholder_data(&self) -> bool {
        self.placeholder_active()
    }

    /// Returns `true` when the data is missing or out of date. It is `false` while the query is disabled. It does not change by itself when the stale time passes.
    pub fn is_stale(&self) -> bool {
        if !self.is_enabled() {
            return false;
        }
        let entry = self.entry();
        entry.fields.data_version.get();
        entry.fields.has_data.get();
        entry.fields.invalidated.get();
        entry.is_stale_for(self.stale)
    }

    /// Returns `true` when the query is allowed to load by itself.
    pub fn is_enabled(&self) -> bool {
        self.enabled.get()
    }

    fn placeholder_active(&self) -> bool {
        let entry = self.entry();
        if entry.fields.has_data.get() || entry.fields.outcome.get() != Outcome::Pending {
            return false;
        }
        if self.placeholder.with_untracked(|p| p.is_some()) {
            return true;
        }
        self.keep_previous
            && self.previous.with_untracked(|p| *p).is_some_and(|prev| {
                prev.owner.is_live() && prev.resource.with_untracked(|r| r.data().is_some())
            })
    }

    /// Loads the data again, even when it is fresh.
    pub fn refetch(&self) {
        self.current.get_untracked().fetch(QueryFetchMode::Force);
    }

    /// Writes data to the cache and clears the error. It does not restart the freshness timer. To restart it too, use `QueryClient::set_data`.
    pub fn set_data(&self, data: T) {
        let entry = self.current.get_untracked();
        entry.resource.update(|r| r.set_data(data));
        entry.meta.update(|m| {
            m.revert = None;
            m.error = None;
            m.outcome = Outcome::Success;
            m.data_updated_at = now_ms();
            m.data_update_count += 1;
            m.data_version += 1;
            m.invalidated = false;
        });
        query_client().touch();
    }

    /// Puts back the data from before the last write. Returns `false` when there is nothing to put back.
    pub fn rollback(&self) -> bool {
        let mut rolled = false;
        let entry = self.current.get_untracked();
        entry.resource.update(|r| rolled = r.rollback_to_previous());
        if rolled {
            entry.meta.update(|m| {
                m.error = None;
                m.outcome = Outcome::Success;
                m.data_version += 1;
            });
        }
        rolled
    }

    /// Returns only the part of the data you select. The view updates only when that part changes.
    ///
    /// # Panics
    ///
    /// When `throw_on_error` is on and the last load failed, or when your function reads or changes the data of the same query.
    pub fn select<U: PartialEq + 'static>(&self, f: impl Fn(&T) -> U + 'static) -> Memo<Option<U>> {
        let query = *self;
        computed(move || query.with(|data| data.map(&f)))
    }
}

/// Loads data for a key and caches it, with default options.
pub fn use_query<T, E, F, Fut>(key: impl Into<QueryKey>, fetcher: F) -> Query<T, E>
where
    T: 'static,
    E: 'static,
    F: Fn(QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    use_query_with(key, QueryOptions::default(), fetcher)
}

/// Loads data for a key with `QueryOptions`.
pub fn use_query_with<T, E, F, Fut>(
    key: impl Into<QueryKey>,
    options: QueryOptions,
    fetcher: F,
) -> Query<T, E>
where
    T: 'static,
    E: 'static,
    F: Fn(QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    use_query_config(key, QueryConfig::from(options), fetcher)
}

/// Loads data for a key with a `QueryConfig`, for example to set `retry_if` or `initial_data`.
pub fn use_query_config<T, E, F, Fut>(
    key: impl Into<QueryKey>,
    config: QueryConfig<T, E>,
    fetcher: F,
) -> Query<T, E>
where
    T: 'static,
    E: 'static,
    F: Fn(QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    let key = key.into();
    use_query_by_config(move || key.clone(), config, fetcher)
}

fn unsubscribed_query<T: 'static, E: 'static, K: Into<QueryKey>>(
    client: QueryClient,
    key: impl Fn() -> K + 'static,
    config: Rc<QueryConfig<T, E>>,
    fetcher: Fetcher<T, E>,
) -> Query<T, E> {
    let initial: QueryKey = untracked(|| key().into());
    let first_config = client.resolve_query_config(&initial, &config);
    let first = Entry::<T, E>::get_or_create(&client, &initial, &first_config);
    first.set_fetcher(fetcher.clone());
    first.hold();
    let current = signal_with(first, SignalEquals::Never);
    let held = Rc::new(Cell::new(first));
    let released = held.clone();
    effect(move || {
        let next_key: QueryKey = key().into();
        untracked(|| {
            if current.get_untracked().key() != next_key {
                let next_config = client.resolve_query_config(&next_key, &config);
                let next = Entry::<T, E>::get_or_create(&client, &next_key, &next_config);
                next.set_fetcher(fetcher.clone());
                next.hold();
                current.get_untracked().unhold();
                held.set(next);
                current.set(next);
            }
        });
    });
    cleanup(move || released.get().unhold());
    Query {
        current,
        enabled: signal(true),
        placeholder: Tracked::new(None::<T>),
        previous: Tracked::new(None::<Entry<T, E>>),
        keep_previous: false,
        stale: first_config.options.cache,
        throw: None,
    }
}

/// Loads data for a key that can change. It loads again when a signal in your key function changes.
pub fn use_query_by<T, E, K, F, Fut>(
    key: impl Fn() -> K + 'static,
    options: QueryOptions,
    fetcher: F,
) -> Query<T, E>
where
    T: 'static,
    E: 'static,
    K: Into<QueryKey>,
    F: Fn(QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    use_query_by_config(key, QueryConfig::from(options), fetcher)
}

/// Loads data for a key that can change, with a `QueryConfig`.
pub fn use_query_by_config<T, E, K, F, Fut>(
    key: impl Fn() -> K + 'static,
    config: QueryConfig<T, E>,
    fetcher: F,
) -> Query<T, E>
where
    T: 'static,
    E: 'static,
    K: Into<QueryKey>,
    F: Fn(QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    observe_by(key, config, plain_fetcher(fetcher), true)
}

pub(crate) fn observe_by<T, E, K>(
    key: impl Fn() -> K + 'static,
    config: QueryConfig<T, E>,
    fetcher: Fetcher<T, E>,
    autoload: bool,
) -> Query<T, E>
where
    T: 'static,
    E: 'static,
    K: Into<QueryKey>,
{
    let client = query_client();
    let config = Rc::new(config);
    let enabled_now =
        |cfg: &QueryConfig<T, E>| cfg.options.enabled.as_ref().is_none_or(|when| when());

    let initial: QueryKey = untracked(|| key().into());
    let first_config = client.resolve_query_config(&initial, &config);
    if !first_config.options.subscribed {
        return unsubscribed_query(client, key, config, fetcher);
    }
    let first = Entry::<T, E>::get_or_create(&client, &initial, &first_config);
    first.set_fetcher(fetcher.clone());
    first.observe();
    let current = signal_with(first, SignalEquals::Never);
    let first_on = untracked(|| enabled_now(&first_config));
    first.update_enabled(None, Some(first_on && autoload));
    let enabled = signal(first_on);
    let obs_enabled = Rc::new(Cell::new(first_on && autoload));
    let obs_enabled_effect = obs_enabled.clone();
    let obs_enabled_cleanup = obs_enabled.clone();
    let keep_previous = first_config.options.keep_previous_data;
    let stale = first_config.options.cache;
    let placeholder = Tracked::new(None::<T>);
    let previous = Tracked::new(None::<Entry<T, E>>);
    let compute_placeholder = |cfg: &QueryConfig<T, E>, prev: Option<&T>| {
        cfg.placeholder_data.as_ref().and_then(|f| f(prev))
    };
    if first.resource.with_untracked(|r| r.data().is_none()) {
        let value = compute_placeholder(&first_config, None);
        placeholder.update(|p| *p = value);
    }

    let observed = Rc::new(Cell::new(first));
    let released = observed.clone();
    let mounted = stored(true);
    let effect_config = config.clone();

    effect(move || {
        let next_key: QueryKey = key().into();
        let next_config = client.resolve_query_config(&next_key, &effect_config);
        let on = enabled_now(&next_config);
        untracked(|| {
            let mounting = mounted.replace(false);
            let shown = current.get_untracked();
            enabled.set(on);
            let entry = if shown.key() == next_key {
                let prev = obs_enabled_effect.replace(on && autoload);
                shown.update_enabled(Some(prev), Some(on && autoload));
                shown
            } else {
                let prev = obs_enabled_effect.replace(on && autoload);
                shown.update_enabled(Some(prev), None);
                let next = Entry::<T, E>::get_or_create(&client, &next_key, &next_config);
                next.set_fetcher(fetcher.clone());
                next.observe();
                next.update_enabled(None, Some(on && autoload));
                if next.resource.with_untracked(|r| r.data().is_none()) {
                    let value = shown
                        .resource
                        .with_untracked(|r| compute_placeholder(&next_config, r.data()));
                    placeholder.update(|p| *p = value);
                } else {
                    placeholder.update(|p| *p = None);
                }
                previous.update(|p| *p = Some(shown));
                current.set(next);
                observed.set(next);
                shown.release();
                next
            };
            if !on {
                return;
            }
            let has_data = entry.resource.with_untracked(|r| r.data().is_some());
            let stale = next_config.options.cache;
            let mode = if !autoload {
                None
            } else if !has_data {
                let refused = mounting
                    && !next_config.options.retry_on_mount
                    && entry.meta.with_untracked(|m| m.outcome) == Outcome::Error;
                (!refused).then_some(QueryFetchMode::Normal)
            } else if !mounting {
                entry.stale_mode(stale)
            } else {
                match next_config.options.refetch_on_mount {
                    RefetchTrigger::Always => Some(QueryFetchMode::Force),
                    RefetchTrigger::IfStale => entry.stale_mode(stale),
                    RefetchTrigger::Never => None,
                }
            };
            if let Some(mode) = mode {
                entry.fetch(mode);
            }
        });
    });

    cleanup(move || {
        let entry = released.get();
        entry.update_enabled(Some(obs_enabled_cleanup.get()), None);
        entry.release();
    });

    let in_background = first_config.options.refetch_interval_in_background;
    if let Some(every) = first_config.options.refetch_interval {
        drop(set_interval(every, move || {
            let entry = current.get_untracked();
            if entry.is_enabled() && (in_background || focus_manager().is_focused()) {
                entry.fetch(QueryFetchMode::Force);
            }
        }));
    }
    if let Some(next_delay) = first_config.options.refetch_interval_fn.clone() {
        drop(spawn(async move {
            while let Some(delay) = next_delay() {
                timer(delay).await;
                let entry = current.get_untracked();
                if entry.is_enabled() && (in_background || focus_manager().is_focused()) {
                    entry.fetch(QueryFetchMode::Force);
                    entry.wait_idle().await;
                }
            }
        }));
    }

    if first_config.options.refetch_on_foreground != RefetchTrigger::Never {
        let trigger = first_config.options.refetch_on_foreground;
        let was = stored(untracked(|| focus_manager().is_focused()));
        effect(move || {
            let now = focus_manager().is_focused();
            let before = was.replace(now);
            if now && !before {
                untracked(|| {
                    let entry = current.get_untracked();
                    let mode = match trigger {
                        RefetchTrigger::Always => Some(QueryFetchMode::Force),
                        _ => entry.stale_mode(stale),
                    };
                    if let Some(mode) = mode
                        && entry.is_enabled()
                    {
                        entry.fetch(mode);
                    }
                });
            }
        });
    }

    if first_config.options.refetch_on_reconnect != RefetchTrigger::Never {
        let trigger = first_config.options.refetch_on_reconnect;
        let was = stored(untracked(|| online_manager().is_online()));
        effect(move || {
            let now = online_manager().is_online();
            let before = was.replace(now);
            if now && !before {
                untracked(|| {
                    let entry = current.get_untracked();
                    let mode = match trigger {
                        RefetchTrigger::Always => Some(QueryFetchMode::Force),
                        _ => entry.stale_mode(stale),
                    };
                    if let Some(mode) = mode
                        && autoload
                        && enabled.get_untracked()
                    {
                        entry.fetch(mode);
                    }
                });
            }
        });
    }

    Query {
        current,
        enabled,
        placeholder,
        previous,
        keep_previous,
        stale,
        throw: config.throw,
    }
}

/// Loads data with a fetcher that also says how long the data stays fresh. The fetcher returns `Fetched`.
pub fn use_query_with_policy<T, E, F, Fut>(
    key: impl Into<QueryKey>,
    options: QueryOptions,
    fetcher: F,
) -> Query<T, E>
where
    T: 'static,
    E: 'static,
    F: Fn(QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<Fetched<T>, E>> + 'static,
{
    let key = key.into();
    observe_by(
        move || key.clone(),
        QueryConfig::from(options),
        policy_fetcher(fetcher),
        true,
    )
}

/// Creates a query that loads only when you call `Query::refetch`.
pub fn use_query_manual<T, E, F, Fut>(key: impl Into<QueryKey>, fetcher: F) -> Query<T, E>
where
    T: 'static,
    E: 'static,
    F: Fn(QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    use_query_manual_opts(key, QueryOptions::default(), fetcher)
}

/// Creates a query that loads only when you call `Query::refetch`, with `QueryOptions`.
pub fn use_query_manual_opts<T, E, F, Fut>(
    key: impl Into<QueryKey>,
    options: QueryOptions,
    fetcher: F,
) -> Query<T, E>
where
    T: 'static,
    E: 'static,
    F: Fn(QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    let key = key.into();
    observe_by(
        move || key.clone(),
        QueryConfig::from(options),
        plain_fetcher(fetcher),
        false,
    )
}

/// Loads data for a key with a fetcher that takes no arguments.
pub fn use_query_unsignalled<T, E, F, Fut>(key: impl Into<QueryKey>, fetcher: F) -> Query<T, E>
where
    T: 'static,
    E: 'static,
    F: Fn() -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    use_query_unsignalled_opts(key, QueryOptions::default(), fetcher)
}

/// Loads data for a key with `QueryOptions` and a fetcher that takes no arguments.
pub fn use_query_unsignalled_opts<T, E, F, Fut>(
    key: impl Into<QueryKey>,
    options: QueryOptions,
    fetcher: F,
) -> Query<T, E>
where
    T: 'static,
    E: 'static,
    F: Fn() -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    use_query_with(key, options, move |_| fetcher())
}
