use std::any::{Any, TypeId};
use std::future::{Future, poll_fn};
use std::marker::PhantomData;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Poll, Waker};
use std::time::Duration;

use gpui_query::{
    CachePolicy, InfiniteQueryResource, NetworkMode, QueryError, QueryKey, QueryStatus,
    RefetchTrigger, RequestId, RequestPolicy, RetryPolicy,
};
use nsh_core::JsonValue;
use nsh_core::element::create_root;
use nsh_core::prelude::*;

use crate::client::{AnyEntry, QueryClient, QueryFilters, QueryState, query_client};
use crate::diagnostics::QueryDiagnostic;
use crate::managers::{focus_manager, online_manager, wait_online};
use crate::now_ms;
use crate::options::{PageDirection, QueryContext};
use crate::query::{FetchQueryError, Meta, settled_status};
use crate::status::{FetchStatus, Outcome};
use crate::tracked::Tracked;

type PageFetcher<P, T, E> =
    Rc<dyn Fn(P, QueryContext) -> Pin<Box<dyn Future<Output = Result<T, E>>>>>;
type NextParam<P, T> = Rc<dyn Fn(&T) -> Option<P>>;

static NEXT_UID: AtomicU64 = AtomicU64::new(1);

/// Settings for a list that loads page by page. Client defaults do not apply here. Unused pages stay in memory for 5 minutes, and you cannot change this.
pub struct InfiniteQueryOptions<P: 'static, T: 'static> {
    meta: Option<JsonValue>,
    initial: P,
    get_next: NextParam<P, T>,
    get_previous: Option<NextParam<P, T>>,
    max_pages: Option<usize>,
    retry: RetryPolicy,
    stale: CachePolicy,
    on_mount: RefetchTrigger,
    on_foreground: RefetchTrigger,
    on_reconnect: RefetchTrigger,
    network: NetworkMode,
}

impl<P, T> InfiniteQueryOptions<P, T> {
    /// Creates options from the first page parameter and a function that gets the next one from a page. Return `None` when there are no more pages.
    pub fn new(initial: P, get_next: impl Fn(&T) -> Option<P> + 'static) -> Self {
        Self {
            meta: None,
            initial,
            get_next: Rc::new(get_next),
            get_previous: None,
            max_pages: None,
            retry: RetryPolicy::default(),
            stale: CachePolicy::default(),
            on_mount: RefetchTrigger::IfStale,
            on_foreground: RefetchTrigger::IfStale,
            on_reconnect: RefetchTrigger::IfStale,
            network: NetworkMode::Online,
        }
    }

    /// Sets how long pages stay fresh. Default: 60 seconds.
    pub fn stale_time(mut self, stale: Duration) -> Self {
        self.stale = CachePolicy::Ttl {
            ttl_ms: stale.as_millis() as u64,
        };
        self
    }

    /// Sets whether to reload when a screen starts using pages that are already cached. Default: `RefetchTrigger::IfStale`.
    pub fn refetch_on_mount(mut self, trigger: RefetchTrigger) -> Self {
        self.on_mount = trigger;
        self
    }

    /// Sets whether to reload when the app returns from the background. Default: `RefetchTrigger::IfStale`.
    pub fn refetch_on_foreground(mut self, trigger: RefetchTrigger) -> Self {
        self.on_foreground = trigger;
        self
    }

    /// The same as `refetch_on_foreground`, under the name TanStack Query uses. Default: `RefetchTrigger::IfStale`.
    pub fn refetch_on_window_focus(self, trigger: RefetchTrigger) -> Self {
        self.refetch_on_foreground(trigger)
    }

    /// Sets whether to reload when the device comes back online. Default: `RefetchTrigger::IfStale`.
    pub fn refetch_on_reconnect(mut self, trigger: RefetchTrigger) -> Self {
        self.on_reconnect = trigger;
        self
    }

    /// Sets what the query does while the device is offline. Default: `NetworkMode::Online`, which waits for a connection.
    pub fn network_mode(mut self, mode: NetworkMode) -> Self {
        self.network = mode;
        self
    }

    /// Adds a JSON value that your fetcher can read from `QueryContext::meta`. Default: none.
    pub fn meta(mut self, meta: JsonValue) -> Self {
        self.meta = Some(meta);
        self
    }

    /// Gets the parameter of the page before the first one. Needed only for lists that also load backwards. Default: none.
    pub fn get_previous(mut self, f: impl Fn(&T) -> Option<P> + 'static) -> Self {
        self.get_previous = Some(Rc::new(f));
        self
    }

    /// Keeps at most this many pages. Loading one more drops a page from the other end. To load a dropped page again, call `InfiniteQuery::refetch` first and wait until it is done. Default: no limit.
    pub fn max_pages(mut self, max: usize) -> Self {
        self.max_pages = Some(max);
        self
    }

    /// Removes the page limit. Default: no limit.
    pub fn unbounded_pages(mut self) -> Self {
        self.max_pages = None;
        self
    }

    /// Sets how often a failed page load is tried again. Default: 3 retries, waiting 1, 2, then 4 seconds.
    pub fn retry(mut self, policy: RetryPolicy) -> Self {
        self.retry = policy;
        self
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Next,
    Previous,
}

struct Pages<P> {
    initial: P,
    next: Option<P>,
    previous: Option<P>,
    params: Vec<P>,
    fetching_side: Option<Side>,
    error_next: bool,
    error_previous: bool,
    epoch: u64,
}

#[derive(Clone, Copy)]
struct IFields {
    pages_epoch: Memo<u64>,
    page_count: Memo<usize>,
    params_epoch: Memo<u64>,
    has_next: Memo<bool>,
    has_previous: Memo<bool>,
    fetching_next: Memo<bool>,
    fetching_previous: Memo<bool>,
    fetching: Memo<bool>,
    paused: Memo<bool>,
    outcome: Memo<Outcome>,
    core_status: Memo<QueryStatus>,
    error_key: Memo<(bool, bool, u32)>,
    data_at: Memo<u64>,
}

impl IFields {
    fn new<P: 'static, T: 'static, E: 'static>(
        resource: Tracked<InfiniteQueryResource<T, E>>,
        meta: Tracked<Meta<E>>,
        pages: Tracked<Pages<P>>,
    ) -> Self {
        Self {
            pages_epoch: computed(move || resource.with(|r| r.data_epoch())),
            page_count: computed(move || resource.with(|r| r.page_count())),
            params_epoch: computed(move || pages.with(|p| p.epoch)),
            has_next: computed(move || resource.with(|r| r.has_next_page())),
            has_previous: computed(move || resource.with(|r| r.has_previous_page())),
            fetching_next: computed(move || {
                meta.with(|m| m.fetching) && pages.with(|p| p.fetching_side == Some(Side::Next))
            }),
            fetching_previous: computed(move || {
                meta.with(|m| m.fetching) && pages.with(|p| p.fetching_side == Some(Side::Previous))
            }),
            fetching: computed(move || meta.with(|m| m.fetching)),
            paused: computed(move || meta.with(|m| m.paused)),
            outcome: computed(move || meta.with(|m| m.outcome)),
            core_status: computed(move || resource.with(|r| r.status())),
            error_key: computed(move || {
                (
                    resource.with(|r| r.error().is_some()),
                    meta.with(|m| m.failure_reason.is_some()),
                    meta.with(|m| m.error_update_count),
                )
            }),
            data_at: computed(move || meta.with(|m| m.data_updated_at)),
        }
    }
}

struct Shared<P: 'static, T: 'static, E: 'static> {
    meta: Option<JsonValue>,
    fetcher: Option<PageFetcher<P, T, E>>,
    get_next: NextParam<P, T>,
    get_previous: Option<NextParam<P, T>>,
    retry: RetryPolicy,
    stale: CachePolicy,
    network: NetworkMode,
    gc: Duration,
    observers: usize,
    gc_timer: Option<Spawned<()>>,
    running: Option<Spawned<()>>,
    refetch_gen: u64,
    refetch_signal: Option<gpui_query::QuerySignal>,
    pending_had_next: Option<bool>,
    waiters: Vec<Waker>,
}

struct Infinite<P, T, E>(PhantomData<(P, T, E)>);

pub(crate) struct InfEntry<P: 'static, T: 'static, E: 'static> {
    uid: u64,
    resource: Tracked<InfiniteQueryResource<T, E>>,
    meta: Tracked<Meta<E>>,
    pages: Tracked<Pages<P>>,
    fields: IFields,
    shared: Stored<Shared<P, T, E>>,
    owner: Owner,
}

impl<P, T, E> Clone for InfEntry<P, T, E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P, T, E> Copy for InfEntry<P, T, E> {}

impl<P: Clone + 'static, T: 'static, E: 'static> AnyEntry for InfEntry<P, T, E> {
    fn uid(&self) -> u64 {
        self.uid
    }

    fn state(&self) -> QueryState {
        let (outcome, fetching, paused, invalidated, data_at, error_at, data_n, error_n, failures) =
            self.meta.with_untracked(|m| {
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
        let has_data = self.resource.with_untracked(|r| r.page_count() > 0);
        let stale = self.shared.with(|s| s.stale);
        QueryState {
            key: self.resource.with_untracked(|r| r.key().clone()),
            status: outcome.status(),
            fetch_status: match (fetching, paused) {
                (true, true) => FetchStatus::Paused,
                (true, false) => FetchStatus::Fetching,
                _ => FetchStatus::Idle,
            },
            data_updated_at: data_at,
            error_updated_at: error_at,
            data_update_count: data_n,
            error_update_count: error_n,
            failure_count: failures,
            is_invalidated: invalidated,
            is_stale: self.is_stale_for(stale),
            observers: self.shared.with(|s| s.observers),
            has_data,
        }
    }

    fn invalidate(&self) {
        self.meta.update(|m| m.invalidated = true);
        query_client().touch();
        if self.shared.with(|s| s.observers) > 0 {
            self.refetch();
        }
    }

    fn cancel(&self) {
        self.cancel_running();
    }

    fn reset(&self) {
        self.reset_pages();
        if self.shared.with(|s| s.observers) > 0 {
            self.fetch_next();
        }
    }

    fn refetch(&self) {
        self.refetch_all();
    }

    fn dispose(&self) {
        self.owner.dispose();
    }

    fn is_held(&self) -> bool {
        self.shared.with(|s| s.observers > 0)
    }

    fn diagnostic(&self, now: u64) -> QueryDiagnostic {
        self.resource.with_untracked(|r| QueryDiagnostic {
            key: r.key().to_path(),
            status: r.status(),
            cache_policy: r.cache_policy().label(),
            cache_age_ms: r.cache_age_ms(now),
            cache_hits: r.cache_hits(),
            retry_count: r.retry_count(),
        })
    }

    fn dehydrate(&self) -> Option<(JsonValue, u64)> {
        None
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl<P: Clone + 'static, T: 'static, E: 'static> InfEntry<P, T, E> {
    fn id(key: &QueryKey) -> (TypeId, QueryKey) {
        (TypeId::of::<Infinite<P, T, E>>(), key.clone())
    }

    fn find(client: &QueryClient, key: &QueryKey) -> Option<Self> {
        client.lookup::<Self>(&Self::id(key))
    }

    fn get_or_create(
        client: &QueryClient,
        key: &QueryKey,
        options: &InfiniteQueryOptions<P, T>,
    ) -> Self {
        if let Some(entry) = Self::find(client, key) {
            entry.configure(options);
            return entry;
        }
        let uid = NEXT_UID.fetch_add(1, Ordering::Relaxed);
        let mut resource = InfiniteQueryResource::<T, E>::new(
            key.clone(),
            CachePolicy::NoCache,
            RequestPolicy::IgnoreWhileLoading,
        );
        resource.set_retry_policy(options.retry.clone());
        let _ = resource.set_max_pages(options.max_pages);
        let (owner, entry) = create_root(|| {
            let resource = Tracked::new(resource);
            let meta = Tracked::new(Meta::default());
            let pages = Tracked::new(Pages {
                initial: options.initial.clone(),
                next: Some(options.initial.clone()),
                previous: None,
                params: Vec::new(),
                fetching_side: None,
                error_next: false,
                error_previous: false,
                epoch: 0,
            });
            InfEntry {
                uid,
                resource,
                meta,
                pages,
                fields: IFields::new(resource, meta, pages),
                shared: stored(Shared {
                    fetcher: None,
                    get_next: options.get_next.clone(),
                    get_previous: options.get_previous.clone(),
                    retry: options.retry.clone(),
                    stale: options.stale,
                    network: options.network,
                    meta: options.meta.clone(),
                    gc: Duration::from_secs(300),
                    observers: 0,
                    gc_timer: None,
                    running: None,
                    refetch_gen: 0,
                    refetch_signal: None,
                    pending_had_next: None,
                    waiters: Vec::new(),
                }),
                owner: Owner::current(),
            }
        });
        let entry = InfEntry { owner, ..entry };
        client.insert(Self::id(key), Rc::new(entry));
        entry.settle();
        entry
    }
    fn update_pages(&self, f: impl FnOnce(&mut Pages<P>)) {
        self.pages.update(|p| {
            p.epoch += 1;
            f(p);
        });
    }

    fn configure(&self, options: &InfiniteQueryOptions<P, T>) {
        self.shared.with(|s| {
            s.get_next = options.get_next.clone();
            s.get_previous = options.get_previous.clone();
            s.retry = options.retry.clone();
            s.stale = options.stale;
            s.network = options.network;
            s.meta = options.meta.clone();
        });
        if self.resource.with_untracked(|r| r.max_pages()) != options.max_pages {
            self.resource.update(|r| {
                let _ = r.set_max_pages(options.max_pages);
            });
        }
    }

    fn set_fetcher(&self, fetcher: PageFetcher<P, T, E>) {
        self.shared.with(|s| s.fetcher = Some(fetcher));
    }

    fn has_fetcher(&self) -> bool {
        self.shared.with(|s| s.fetcher.is_some())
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

    fn settle(&self) {
        if self.shared.with(|s| s.observers) > 0 {
            return;
        }
        if !query_client().is_registered(self.uid) {
            self.owner.dispose();
            return;
        }
        let entry = *self;
        let id = Self::id(&entry.resource.with_untracked(|r| r.key().clone()));
        let uid = self.uid;
        let gc = self.shared.with(|s| s.gc);
        let timer = self.owner.run(|| {
            nsh_core::element::set_timeout(gc, move || {
                query_client().evict_uid(&id, uid);
            })
        });
        let previous = self.shared.with(|s| s.gc_timer.replace(timer));
        if let Some(previous) = previous {
            previous.cancel();
        }
    }

    fn page_count(&self) -> usize {
        self.resource.with_untracked(|r| r.page_count())
    }

    fn is_stale_for(&self, stale: CachePolicy) -> bool {
        let (invalidated, data_at) = self
            .meta
            .with_untracked(|m| (m.invalidated, m.data_updated_at));
        invalidated || self.page_count() == 0 || !stale.is_fresh(now_ms().saturating_sub(data_at))
    }

    fn refresh(&self, trigger: RefetchTrigger, stale: CachePolicy) {
        let wanted = match trigger {
            RefetchTrigger::Always => true,
            RefetchTrigger::IfStale => self.is_stale_for(stale),
            RefetchTrigger::Never => false,
        };
        if wanted && !self.meta.with_untracked(|m| m.fetching) {
            self.refetch_all();
        }
    }

    async fn pause_while_offline(&self, failures: u32) {
        let pause = !online_manager().is_online()
            && match self.shared.with(|s| s.network) {
                NetworkMode::Online => true,
                NetworkMode::OfflineFirst => failures > 0,
                NetworkMode::Always => false,
            };
        if pause {
            self.meta.update(|m| m.paused = true);
            query_client().touch();
            wait_online(false).await;
            self.meta.update(|m| m.paused = false);
            query_client().touch();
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

    async fn wait_idle(self) {
        poll_fn(move |cx| {
            if !self.meta.with_untracked(|m| m.fetching) {
                return Poll::Ready(());
            }
            self.shared.with(|s| s.waiters.push(cx.waker().clone()));
            Poll::Pending
        })
        .await
    }

    fn cancel_running(&self) {
        let (running, refetch_signal, had_next) = self.shared.with(|s| {
            s.refetch_gen = s.refetch_gen.wrapping_add(1);
            (
                s.running.take(),
                s.refetch_signal.take(),
                s.pending_had_next.take(),
            )
        });
        if let Some(task) = running {
            task.cancel();
        }
        if let Some(signal) = refetch_signal {
            signal.cancel();
        }
        self.resource.update(|r| {
            if let Some(signal) = r.signal() {
                signal.cancel();
            }
            if let Some(id) = r.active_request_id() {
                let _ = r.accept_current_request(id);
                r.mark_ignored_result();
            }
            if let Some(had) = had_next {
                r.set_has_next_page(had);
            }
        });
        self.pages.update(|p| p.fetching_side = None);
        self.meta.update(|m| {
            m.fetching = false;
            m.paused = false;
        });
        query_client().touch();
        self.wake_waiters();
    }

    fn reset_pages(&self) {
        self.cancel_running();
        self.resource.update(InfiniteQueryResource::reset);
        self.update_pages(|p| {
            p.next = Some(p.initial.clone());
            p.previous = None;
            p.params.clear();
            p.fetching_side = None;
            p.error_next = false;
            p.error_previous = false;
        });
        self.meta.update(|m| *m = Meta::default());
        query_client().touch();
    }

    fn fetch_next(&self) {
        let Some(param) = self.pages.with_untracked(|p| p.next.clone()) else {
            return;
        };
        if !self.has_fetcher() {
            return;
        }
        let now = now_ms();
        if let Some(request_id) = self.begin(|r| r.begin_fetch_next_with_id(None, now)) {
            self.start(request_id, param, Side::Next);
        }
    }

    fn begin(
        &self,
        fetch: impl FnOnce(&mut InfiniteQueryResource<T, E>) -> Option<RequestId>,
    ) -> Option<RequestId> {
        let idle = !self.meta.with_untracked(|m| m.fetching);
        let mut began = None;
        self.resource.update(|r| {
            // why: gpui-query keeps the fetching direction after a cancel and ignores that side.
            if idle {
                r.set_request_policy(RequestPolicy::LatestWins);
            }
            began = fetch(r);
            r.set_request_policy(RequestPolicy::IgnoreWhileLoading);
        });
        began
    }

    fn fetch_previous(&self) {
        let Some(param) = self.pages.with_untracked(|p| p.previous.clone()) else {
            return;
        };
        if !self.has_fetcher() {
            return;
        }
        let now = now_ms();
        if let Some(request_id) = self.begin(|r| r.begin_fetch_previous_with_id(None, now)) {
            self.start(request_id, param, Side::Previous);
        }
    }

    fn start(&self, request_id: RequestId, param: P, side: Side) {
        self.pages.update(|p| p.fetching_side = Some(side));
        self.meta.update(|m| {
            m.fetching = true;
            m.failure_count = 0;
            m.failure_reason = None;
        });
        query_client().touch();
        let entry = *self;
        let task = self
            .owner
            .run(|| spawn(async move { entry.load_page(request_id, param, side).await }));
        let previous = self.shared.with(|s| s.running.replace(task));
        if let Some(previous) = previous {
            previous.cancel();
        }
    }

    async fn load_page(self, request_id: RequestId, param: P, side: Side) {
        let Some(fetcher) = self.shared.with(|s| s.fetcher.clone()) else {
            return;
        };
        let retry = self.shared.with(|s| s.retry.clone());
        let mut attempt = 0;
        loop {
            self.pause_while_offline(attempt).await;
            let (key, signal) = self
                .resource
                .with_untracked(|r| (r.key().clone(), r.signal().cloned().unwrap_or_default()));
            let result = fetcher(
                param.clone(),
                QueryContext {
                    key,
                    signal,
                    meta: self.shared.with(|s| s.meta.clone()),
                    client: query_client(),
                    direction: Some(match side {
                        Side::Next => PageDirection::Next,
                        Side::Previous => PageDirection::Previous,
                    }),
                },
            )
            .await;
            if !self.is_current(request_id) {
                self.resource
                    .update(InfiniteQueryResource::mark_ignored_result);
                return;
            }
            match result {
                Ok(page) => {
                    self.commit_page(request_id, param, page, side);
                    return;
                }
                Err(_) if retry.should_retry(attempt) => {
                    let delay = retry.delay_for_attempt(attempt);
                    attempt += 1;
                    self.resource.update(InfiniteQueryResource::increment_retry);
                    timer(Duration::from_millis(delay)).await;
                }
                Err(error) => {
                    self.resource.update(|r| {
                        r.complete_page_failure(request_id, error);
                    });
                    self.update_pages(|p| match side {
                        Side::Next => p.error_next = true,
                        Side::Previous => p.error_previous = true,
                    });
                    self.finish(Outcome::Error);
                    return;
                }
            }
        }
    }

    fn commit_page(&self, request_id: RequestId, param: P, page: T, side: Side) {
        let (next, previous) = self.shared.with(|s| {
            (
                (s.get_next)(&page),
                s.get_previous.as_ref().and_then(|f| f(&page)),
            )
        });
        let first_page = self.page_count() == 0;
        let has_more = match side {
            Side::Next => next.is_some(),
            Side::Previous => previous.is_some(),
        };
        let now = now_ms();
        self.resource.update(|r| {
            r.reset_retry_count();
            r.complete_page_success(request_id, page, has_more, side == Side::Next, now);
            if side == Side::Next && first_page {
                r.set_has_previous_page(previous.is_some());
            }
        });
        let count = self.page_count();
        self.update_pages(|p| {
            let sets_previous = side == Side::Previous || first_page;
            match side {
                Side::Next => {
                    p.next = next;
                    p.params.push(param);
                }
                Side::Previous => p.params.insert(0, param),
            }
            if sets_previous {
                p.previous = previous;
            }
            while p.params.len() > count {
                match side {
                    Side::Next => {
                        p.params.remove(0);
                    }
                    Side::Previous => {
                        p.params.pop();
                    }
                }
            }
            p.error_next = false;
            p.error_previous = false;
        });
        self.finish(Outcome::Success);
    }

    fn finish(&self, outcome: Outcome) {
        let now = now_ms();
        self.pages.update(|p| p.fetching_side = None);
        self.meta.update(|m| {
            m.fetching = false;
            m.outcome = outcome;
            if outcome == Outcome::Success {
                m.data_updated_at = now;
                m.data_update_count += 1;
                m.failure_count = 0;
                m.failure_reason = None;
                m.invalidated = false;
            } else {
                m.error_updated_at = now;
                m.error_update_count += 1;
            }
        });
        query_client().touch();
        self.wake_waiters();
    }

    fn refetch_all(&self) {
        let params = self.pages.with_untracked(|p| p.params.clone());
        if params.is_empty() {
            self.fetch_next();
            return;
        }
        if !self.has_fetcher() {
            return;
        }
        self.cancel_running();
        let now = now_ms();
        let had_next = self.resource.with_untracked(|r| r.has_next_page());
        let mut began = None;
        self.resource.update(|r| {
            r.set_has_next_page(true);
            began = r.begin_fetch_next_with_id(None, now);
        });
        let fallback_signal = began.is_none().then(gpui_query::QuerySignal::default);
        let generation = self.shared.with(|s| {
            s.refetch_gen = s.refetch_gen.wrapping_add(1);
            s.refetch_signal = fallback_signal.clone();
            s.pending_had_next = Some(had_next);
            s.refetch_gen
        });
        self.pages.update(|p| p.fetching_side = None);
        self.meta.update(|m| m.fetching = true);
        query_client().touch();
        let entry = *self;
        let task = self.owner.run(|| {
            spawn(async move {
                entry
                    .refetch_pages(generation, began, params, had_next, fallback_signal)
                    .await;
            })
        });
        self.shared.with(|s| s.running = Some(task));
    }

    async fn refetch_pages(
        self,
        generation: u64,
        request_id: Option<RequestId>,
        params: Vec<P>,
        had_next: bool,
        fallback_signal: Option<gpui_query::QuerySignal>,
    ) {
        let Some(fetcher) = self.shared.with(|s| s.fetcher.clone()) else {
            return;
        };
        let (get_next, get_previous, retry) = self
            .shared
            .with(|s| (s.get_next.clone(), s.get_previous.clone(), s.retry.clone()));
        let mut loaded: Vec<(P, T)> = Vec::with_capacity(params.len());
        for param in params {
            let mut attempt = 0;
            let result = loop {
                self.pause_while_offline(attempt).await;
                let (key, signal) = self.resource.with_untracked(|r| {
                    let signal = if request_id.is_some() {
                        r.signal().cloned().unwrap_or_default()
                    } else {
                        fallback_signal.clone().unwrap_or_default()
                    };
                    (r.key().clone(), signal)
                });
                let result = fetcher(
                    param.clone(),
                    QueryContext {
                        key,
                        signal,
                        meta: self.shared.with(|s| s.meta.clone()),
                        client: query_client(),
                        direction: Some(PageDirection::Next),
                    },
                )
                .await;
                if result.is_ok() || !retry.should_retry(attempt) {
                    break result;
                }
                let delay = retry.delay_for_attempt(attempt);
                attempt += 1;
                timer(Duration::from_millis(delay)).await;
            };
            let active = self.shared.with(|s| s.refetch_gen == generation)
                && request_id.is_none_or(|id| self.is_current(id));
            if !active {
                if request_id.is_some() {
                    self.resource
                        .update(InfiniteQueryResource::mark_ignored_result);
                }
                return;
            }
            match result {
                Ok(page) => loaded.push((param, page)),
                Err(error) => {
                    self.shared.with(|s| {
                        s.refetch_signal = None;
                        s.pending_had_next = None;
                    });
                    if let Some(id) = request_id {
                        self.resource.update(|r| {
                            r.set_has_next_page(had_next);
                            r.complete_page_failure(id, error);
                        });
                        self.meta.update(|m| m.failure_reason = None);
                    } else {
                        self.resource.update(|r| r.set_has_next_page(had_next));
                        // Store error on meta because gpui-query requires a RequestId.
                        self.meta.update(|m| m.failure_reason = Some(error));
                    }
                    self.finish(Outcome::Error);
                    return;
                }
            }
        }
        self.shared.with(|s| {
            s.refetch_signal = None;
            s.pending_had_next = None;
        });
        let next = loaded.last().and_then(|(_, page)| get_next(page));
        let previous = loaded
            .first()
            .and_then(|(_, page)| get_previous.as_ref().and_then(|f| f(page)));
        let now = now_ms();
        let params: Vec<P> = loaded.iter().map(|(p, _)| p.clone()).collect();
        let mut pages: Vec<T> = loaded.into_iter().map(|(_, page)| page).collect();
        let last = pages.pop();
        self.resource.update(|r| {
            r.reset();
            for page in pages {
                r.append_page(page);
            }
            r.set_has_previous_page(previous.is_some());
            r.set_has_next_page(true);
            if let Some(last) = last
                && let Some(next_id) = r.begin_fetch_next_with_id(None, now)
            {
                r.complete_page_success(next_id, last, next.is_some(), true, now);
            }
        });
        self.update_pages(|p| {
            p.next = next;
            p.previous = previous;
            p.params = params;
            p.error_next = false;
            p.error_previous = false;
        });
        self.finish(Outcome::Success);
    }
}

impl QueryClient {
    /// Returns the state of every cached infinite query with these page parameter, page, and error types.
    pub fn all_infinite_queries<P: Clone + 'static, T: 'static, E: 'static>(
        &self,
    ) -> Vec<QueryState> {
        self.matching(&QueryFilters::default())
            .into_iter()
            .filter(|entry| entry.as_any().downcast_ref::<InfEntry<P, T, E>>().is_some())
            .map(|entry| entry.state())
            .collect()
    }
}

/// What `use_infinite_query` returns. Its methods read the loaded pages and load more.
pub struct InfiniteQuery<P: 'static, T: 'static, E: 'static = QueryError> {
    entry: InfEntry<P, T, E>,
}

impl<P, T, E> Clone for InfiniteQuery<P, T, E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P, T, E> Copy for InfiniteQuery<P, T, E> {}

impl<P: Clone + 'static, T: 'static, E: 'static> InfiniteQuery<P, T, E> {
    /// Returns every loaded page, in order.
    pub fn pages(&self) -> Vec<Arc<T>> {
        self.entry.fields.pages_epoch.get();
        self.entry
            .resource
            .with_untracked(|r| r.pages().iter().cloned().collect())
    }

    /// Returns how many pages are loaded.
    pub fn page_count(&self) -> usize {
        self.entry.fields.page_count.get()
    }

    /// Returns the parameter that loaded each page, in the same order as `pages`.
    pub fn page_params(&self) -> Vec<P> {
        self.entry.fields.params_epoch.get();
        self.entry.pages.with_untracked(|p| p.params.clone())
    }

    /// Returns `true` when there is a later page to load.
    pub fn has_next_page(&self) -> bool {
        self.entry.fields.has_next.get()
    }

    /// Returns `true` when there is an earlier page to load.
    pub fn has_previous_page(&self) -> bool {
        self.entry.fields.has_previous.get()
    }

    /// Returns `true` while the first page or the next page loads.
    pub fn is_fetching_next_page(&self) -> bool {
        self.entry.fields.fetching_next.get()
    }

    /// Returns `true` while the previous page loads.
    pub fn is_fetching_previous_page(&self) -> bool {
        self.entry.fields.fetching_previous.get()
    }

    /// Returns `true` when the last error came from loading the next page.
    pub fn is_fetch_next_page_error(&self) -> bool {
        self.entry.fields.params_epoch.get();
        self.entry.fields.error_key.get();
        self.entry.pages.with_untracked(|p| p.error_next)
            && self.entry.resource.with_untracked(|r| r.error().is_some())
    }

    /// Returns `true` when the last error came from loading the previous page.
    pub fn is_fetch_previous_page_error(&self) -> bool {
        self.entry.fields.params_epoch.get();
        self.entry.fields.error_key.get();
        self.entry.pages.with_untracked(|p| p.error_previous)
            && self.entry.resource.with_untracked(|r| r.error().is_some())
    }

    /// Returns when a page last loaded, in Unix milliseconds.
    pub fn data_updated_at(&self) -> u64 {
        self.entry.fields.data_at.get()
    }

    /// Returns `true` while any page loads. It is `false` while the load waits for a connection.
    pub fn is_fetching(&self) -> bool {
        self.entry.fields.fetching.get() && !self.entry.fields.paused.get()
    }

    /// Returns `true` while a page load waits for a connection.
    pub fn is_paused(&self) -> bool {
        self.entry.fields.fetching.get() && self.entry.fields.paused.get()
    }

    /// Returns the detailed `QueryStatus`.
    pub fn status(&self) -> QueryStatus {
        let fields = self.entry.fields;
        settled_status(
            fields.core_status.get(),
            fields.fetching.get(),
            fields.outcome.get(),
        )
    }

    /// Returns `true` until the first page loads or fails.
    pub fn is_pending(&self) -> bool {
        let status = self.status();
        self.entry.fields.page_count.get() == 0
            && matches!(status, QueryStatus::Idle | QueryStatus::LoadingEmpty)
    }

    /// Returns the error of the last failed page load, if any.
    pub fn error(&self) -> Option<E>
    where
        E: Clone,
    {
        self.entry.fields.error_key.get();
        self.entry
            .meta
            .with_untracked(|m| m.failure_reason.clone())
            .or_else(|| self.entry.resource.with_untracked(|r| r.error().cloned()))
    }

    /// Loads the next page. Does nothing when there is none, or while the next page or a reload is running. It cancels a running load of the previous page.
    pub fn fetch_next_page(&self) {
        self.entry.fetch_next();
    }

    /// Loads the previous page. Does nothing when there is none, or while the previous page is loading. It cancels any other running load of this list.
    pub fn fetch_previous_page(&self) {
        self.entry.fetch_previous();
    }

    /// Loads all loaded pages again, one after the other.
    pub fn refetch(&self) {
        self.entry.refetch_all();
    }

    /// Drops all pages and loads the first one again.
    pub fn reset(&self) {
        self.entry.reset_pages();
        self.entry.fetch_next();
    }
}

/// Loads a list page by page and keeps all loaded pages under one key.
pub fn use_infinite_query<P, T, E, F, Fut>(
    key: impl Into<QueryKey>,
    options: InfiniteQueryOptions<P, T>,
    fetch_page: F,
) -> InfiniteQuery<P, T, E>
where
    P: Clone + 'static,
    T: 'static,
    E: 'static,
    F: Fn(P, QueryContext) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    let client = query_client();
    let key = key.into();
    let entry = InfEntry::<P, T, E>::get_or_create(&client, &key, &options);
    let fetcher: PageFetcher<P, T, E> =
        Rc::new(move |param, context| Box::pin(fetch_page(param, context)));
    entry.set_fetcher(fetcher);
    entry.observe();
    let stale = options.stale;
    if entry.page_count() == 0 {
        entry.fetch_next();
    } else {
        entry.refresh(options.on_mount, stale);
    }
    let trigger = options.on_foreground;
    let focused = stored(untracked(|| focus_manager().is_focused()));
    effect(move || {
        let now = focus_manager().is_focused();
        let before = focused.replace(now);
        if now && !before {
            untracked(|| entry.refresh(trigger, stale));
        }
    });
    let trigger = options.on_reconnect;
    let online = stored(untracked(|| online_manager().is_online()));
    effect(move || {
        let now = online_manager().is_online();
        let before = online.replace(now);
        if now && !before {
            untracked(|| entry.refresh(trigger, stale));
        }
    });
    cleanup(move || entry.release());
    InfiniteQuery { entry }
}

impl QueryClient {
    /// Starts loading the first page in the background when no page is cached. It returns at once. A failed load is tried again 3 times by default.
    pub fn prefetch_infinite_query<P, T, E, F, Fut>(
        &self,
        key: impl Into<QueryKey>,
        options: InfiniteQueryOptions<P, T>,
        fetch_page: F,
    ) where
        P: Clone + 'static,
        T: 'static,
        E: 'static,
        F: Fn(P, QueryContext) -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        let key = key.into();
        let entry = InfEntry::<P, T, E>::get_or_create(self, &key, &options);
        let fetcher: PageFetcher<P, T, E> =
            Rc::new(move |param, context| Box::pin(fetch_page(param, context)));
        entry.set_fetcher(fetcher);
        if entry.page_count() == 0 {
            entry.fetch_next();
        }
    }

    /// Returns the cached pages, or loads the first page when there are none. A failed load is tried again 3 times by default.
    ///
    /// # Errors
    ///
    /// `FetchQueryError::Failed` with your error when the load fails, and `FetchQueryError::Cancelled` when it is cancelled. An earlier failed load also counts, even when pages are cached.
    pub async fn ensure_infinite_query_data<P, T, E, F, Fut>(
        &self,
        key: impl Into<QueryKey>,
        options: InfiniteQueryOptions<P, T>,
        fetch_page: F,
    ) -> Result<Vec<Arc<T>>, FetchQueryError<E>>
    where
        P: Clone + 'static,
        T: 'static,
        E: Clone + 'static,
        F: Fn(P, QueryContext) -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        let key = key.into();
        let entry = InfEntry::<P, T, E>::get_or_create(self, &key, &options);
        let fetcher: PageFetcher<P, T, E> =
            Rc::new(move |param, context| Box::pin(fetch_page(param, context)));
        entry.set_fetcher(fetcher);
        if entry.page_count() == 0 {
            entry.fetch_next();
        }
        entry.wait_idle().await;
        settled_infinite(entry)
    }

    /// The same as `fetch_infinite_query`.
    ///
    /// # Errors
    ///
    /// `FetchQueryError::Failed` with your error when the load fails, and `FetchQueryError::Cancelled` when it is cancelled.
    pub async fn infinite_query<P, T, E, F, Fut>(
        &self,
        key: impl Into<QueryKey>,
        options: InfiniteQueryOptions<P, T>,
        fetch_page: F,
    ) -> Result<Vec<Arc<T>>, FetchQueryError<E>>
    where
        P: Clone + 'static,
        T: 'static,
        E: Clone + 'static,
        F: Fn(P, QueryContext) -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        self.fetch_infinite_query(key, options, fetch_page).await
    }

    /// Loads all cached pages again, or the first page when there are none, and returns them. A failed page load is tried again 3 times by default.
    ///
    /// # Errors
    ///
    /// `FetchQueryError::Failed` with your error when the load fails, and `FetchQueryError::Cancelled` when it is cancelled.
    pub async fn fetch_infinite_query<P, T, E, F, Fut>(
        &self,
        key: impl Into<QueryKey>,
        options: InfiniteQueryOptions<P, T>,
        fetch_page: F,
    ) -> Result<Vec<Arc<T>>, FetchQueryError<E>>
    where
        P: Clone + 'static,
        T: 'static,
        E: Clone + 'static,
        F: Fn(P, QueryContext) -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        let key = key.into();
        let entry = InfEntry::<P, T, E>::get_or_create(self, &key, &options);
        let fetcher: PageFetcher<P, T, E> =
            Rc::new(move |param, context| Box::pin(fetch_page(param, context)));
        entry.set_fetcher(fetcher);
        entry.refetch_all();
        entry.wait_idle().await;
        settled_infinite(entry)
    }
}

fn settled_infinite<P: Clone + 'static, T: 'static, E: Clone + 'static>(
    entry: InfEntry<P, T, E>,
) -> Result<Vec<Arc<T>>, FetchQueryError<E>> {
    if entry.meta.with_untracked(|m| m.outcome) == Outcome::Error {
        let error = entry
            .meta
            .with_untracked(|m| m.failure_reason.clone())
            .or_else(|| entry.resource.with_untracked(|r| r.error().cloned()));
        return Err(match error {
            Some(error) => FetchQueryError::Failed(error),
            None => FetchQueryError::Cancelled,
        });
    }
    let pages = entry
        .resource
        .with_untracked(|r| r.pages().iter().cloned().collect::<Vec<_>>());
    if !pages.is_empty() {
        return Ok(pages);
    }
    let error = entry.resource.with_untracked(|r| r.error().cloned());
    Err(match error {
        Some(error) => FetchQueryError::Failed(error),
        None => FetchQueryError::Cancelled,
    })
}
