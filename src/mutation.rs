use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use gpui_query::{
    MutationResource, MutationStatus, NetworkMode, QueryError, QueryKey, QuerySignal, RetryPolicy,
};
use nsh_core::element::create_root;
use nsh_core::prelude::*;

use crate::cache::MutationEvent;
use crate::client::{QueryClient, query_client};
use crate::diagnostics::MutationDiagnostic;
use crate::managers::{online_manager, wait_online};
use crate::now_ms;
use crate::tracked::Tracked;

type Hook<A> = Option<Rc<dyn Fn(&A)>>;
type Hook2<A, B> = Option<Rc<dyn Fn(&A, &B)>>;
type HookCtx<A, C> = Rc<dyn Fn(&A, &C)>;
type HookCtx2<A, B, C> = Rc<dyn Fn(&A, &B, &C)>;
type MutateFn<V, C> = Rc<dyn Fn(&V) -> C>;
type RetryDelayFn<E> = Rc<dyn Fn(u32, &E) -> Duration>;

fn dup_value<X: Clone>(value: &X) -> X {
    value.clone()
}

type Dup<T, E> = (fn(&T) -> T, fn(&E) -> E);

/// Callbacks for one call. Pass them to `Mutation::mutate_with`. They run only if this is still the latest call and the screen is still open.
#[non_exhaustive]
pub struct MutateOptions<V, T, E> {
    /// Runs with the result and the input after this call succeeds. Default: `None`.
    pub on_success: Hook2<T, V>,
    /// Runs with the error and the input after this call fails. Default: `None`.
    pub on_error: Hook2<E, V>,
    /// Runs with the input after this call succeeds or fails. Default: `None`.
    pub on_settled: Hook<V>,
}

impl<V, T, E> Default for MutateOptions<V, T, E> {
    fn default() -> Self {
        Self {
            on_success: None,
            on_error: None,
            on_settled: None,
        }
    }
}

impl<V, T, E> MutateOptions<V, T, E> {
    /// Creates an empty set of callbacks.
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs `f` with the result and the input after this call succeeds. Default: none.
    pub fn on_success(mut self, f: impl Fn(&T, &V) + 'static) -> Self {
        self.on_success = Some(Rc::new(f));
        self
    }

    /// Runs `f` with the error and the input after this call fails. Default: none.
    pub fn on_error(mut self, f: impl Fn(&E, &V) + 'static) -> Self {
        self.on_error = Some(Rc::new(f));
        self
    }

    /// Runs `f` with the input after this call succeeds or fails. Default: none.
    pub fn on_settled(mut self, f: impl Fn(&V) + 'static) -> Self {
        self.on_settled = Some(Rc::new(f));
        self
    }
}

type Mutator<V, T, E> = Rc<dyn Fn(V, QuerySignal) -> Pin<Box<dyn Future<Output = Result<T, E>>>>>;

/// Settings for a mutation, such as retries and what to do after it succeeds.
pub struct MutationOptions<V: 'static, T: 'static, E: 'static = QueryError, C: 'static = ()> {
    retry: RetryPolicy,
    retry_set: bool,
    retry_delay: Option<RetryDelayFn<E>>,
    throw: Option<fn(&E) -> String>,
    network: NetworkMode,
    network_set: bool,
    gc: Duration,
    gc_set: bool,
    mutation_key: Option<QueryKey>,
    scope: Option<String>,
    invalidates: Vec<QueryKey>,
    on_mutate: Option<MutateFn<V, C>>,
    on_success: Hook2<T, V>,
    on_success_ctx: Option<HookCtx2<T, V, C>>,
    on_error: Hook2<E, V>,
    on_error_ctx: Option<HookCtx2<E, V, C>>,
    on_settled: Hook<V>,
    on_settled_ctx: Option<HookCtx<V, C>>,
}

impl<V, T, E> Default for MutationOptions<V, T, E, ()> {
    fn default() -> Self {
        Self {
            retry: RetryPolicy::no_retries(),
            retry_set: false,
            retry_delay: None,
            throw: None,
            network: NetworkMode::Online,
            network_set: false,
            gc: Duration::from_secs(300),
            gc_set: false,
            mutation_key: None,
            scope: None,
            invalidates: Vec::new(),
            on_mutate: None,
            on_success: None,
            on_success_ctx: None,
            on_error: None,
            on_error_ctx: None,
            on_settled: None,
            on_settled_ctx: None,
        }
    }
}

impl<V, T, E> MutationOptions<V, T, E, ()> {
    /// Creates options with every default listed here.
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs `f` with the input before the request. Its result goes to the `_ctx` callbacks. Default: none.
    pub fn on_mutate<C: 'static>(
        self,
        f: impl Fn(&V) -> C + 'static,
    ) -> MutationOptions<V, T, E, C> {
        MutationOptions {
            retry: self.retry,
            retry_set: self.retry_set,
            retry_delay: self.retry_delay,
            throw: self.throw,
            network: self.network,
            network_set: self.network_set,
            gc: self.gc,
            gc_set: self.gc_set,
            mutation_key: self.mutation_key,
            scope: self.scope,
            invalidates: self.invalidates,
            on_mutate: Some(Rc::new(f)),
            on_success: self.on_success,
            on_success_ctx: None,
            on_error: self.on_error,
            on_error_ctx: None,
            on_settled: self.on_settled,
            on_settled_ctx: None,
        }
    }
}

impl<V, T, E, C> MutationOptions<V, T, E, C> {
    /// Sets how often a failed call is tried again. Default: `RetryPolicy::no_retries()`.
    pub fn retry(mut self, policy: RetryPolicy) -> Self {
        self.retry = policy;
        self.retry_set = true;
        self
    }

    /// Makes `Mutation::error` panic with the error after a failure. Catch it with `catch_error`. Web builds and builds with `panic = "abort"` cannot catch it, so the app stops. Default: off.
    pub fn throw_on_error(mut self) -> Self
    where
        E: std::fmt::Debug,
    {
        self.throw = Some(|error: &E| format!("{error:?}"));
        self
    }

    /// Sets the wait before each retry from the number of earlier failures and the error. Default: not set, so `retry` decides.
    pub fn retry_delay(mut self, delay: impl Fn(u32, &E) -> Duration + 'static) -> Self {
        self.retry_delay = Some(Rc::new(delay));
        self
    }

    /// Sets what the mutation does while the device is offline. Default: `NetworkMode::Online`, which waits for a connection.
    pub fn network_mode(mut self, mode: NetworkMode) -> Self {
        self.network = mode;
        self.network_set = true;
        self
    }

    /// Sets how long a finished mutation stays listed after its screen closes. Default: 5 minutes.
    pub fn gc_time(mut self, after: Duration) -> Self {
        self.gc = after;
        self.gc_set = true;
        self
    }

    /// Names the mutation, so filters and `set_mutation_defaults` can find it. Default: none.
    pub fn mutation_key(mut self, key: impl Into<QueryKey>) -> Self {
        self.mutation_key = Some(key.into());
        self
    }

    /// Runs mutations with the same scope one after the other. Default: none, so they run at the same time.
    pub fn scope(mut self, id: impl Into<String>) -> Self {
        self.scope = Some(id.into());
        self
    }

    /// Marks queries whose key starts with `prefix` as out of date after a success. Call it again to add more. Default: none.
    pub fn invalidates(mut self, prefix: impl Into<QueryKey>) -> Self {
        self.invalidates.push(prefix.into());
        self
    }

    /// Runs `f` with the result and the input after a success. Default: none.
    pub fn on_success(mut self, f: impl Fn(&T, &V) + 'static) -> Self {
        self.on_success = Some(Rc::new(f));
        self
    }

    /// The same as `on_success`, and also passes the value from `on_mutate`. Default: none.
    pub fn on_success_ctx(mut self, f: impl Fn(&T, &V, &C) + 'static) -> Self {
        self.on_success_ctx = Some(Rc::new(f));
        self
    }

    /// Runs `f` with the error and the input after a failure. Default: none.
    pub fn on_error(mut self, f: impl Fn(&E, &V) + 'static) -> Self {
        self.on_error = Some(Rc::new(f));
        self
    }

    /// The same as `on_error`, and also passes the value from `on_mutate`. Default: none.
    pub fn on_error_ctx(mut self, f: impl Fn(&E, &V, &C) + 'static) -> Self {
        self.on_error_ctx = Some(Rc::new(f));
        self
    }

    /// Runs `f` with the input after a success or a failure. Default: none.
    pub fn on_settled(mut self, f: impl Fn(&V) + 'static) -> Self {
        self.on_settled = Some(Rc::new(f));
        self
    }

    /// The same as `on_settled`, and also passes the value from `on_mutate`. Default: none.
    pub fn on_settled_ctx(mut self, f: impl Fn(&V, &C) + 'static) -> Self {
        self.on_settled_ctx = Some(Rc::new(f));
        self
    }
}

/// The state of one mutation, without its data.
#[derive(Clone, Debug, PartialEq)]
pub struct MutationState {
    /// Whether it is idle, running, done, or failed.
    pub status: MutationStatus,
    /// Whether it waits for a connection or for another mutation in its scope.
    pub is_paused: bool,
    /// When it started, in Unix milliseconds. `0` when it never ran.
    pub submitted_at: u64,
    /// How many attempts of the latest run failed.
    pub failure_count: u32,
    /// The key you set, if any.
    pub mutation_key: Option<QueryKey>,
    /// The scope you set, if any.
    pub scope: Option<String>,
}

pub(crate) trait AnyMutation {
    fn state(&self) -> MutationState;
    fn diagnostic(&self) -> MutationDiagnostic;
}

struct MutMeta<E> {
    submitted_at: u64,
    paused: bool,
    failure_count: u32,
    failure_reason: Option<E>,
    data_epoch: u64,
    variables_epoch: u64,
    context_epoch: u64,
}

impl<E> Default for MutMeta<E> {
    fn default() -> Self {
        Self {
            submitted_at: 0,
            paused: false,
            failure_count: 0,
            failure_reason: None,
            data_epoch: 0,
            variables_epoch: 0,
            context_epoch: 0,
        }
    }
}

struct Shared<V: 'static, T: 'static, E: 'static, C: 'static> {
    mutator: Mutator<V, T, E>,
    options: MutationOptions<V, T, E, C>,
    generation: u64,
    in_flight: usize,
    unmounted: bool,
    signals: Vec<(u64, QuerySignal)>,
}

#[derive(Clone, Copy)]
pub(crate) struct MFields {
    data_epoch: Memo<u64>,
    variables_epoch: Memo<u64>,
    context_epoch: Memo<u64>,
    status: Memo<MutationStatus>,
    paused: Memo<bool>,
    failures: Memo<u32>,
    submitted: Memo<u64>,
}

impl MFields {
    fn new<V: 'static, T: 'static, E: 'static>(
        resource: Tracked<MutationResource<V, T, E>>,
        meta: Tracked<MutMeta<E>>,
    ) -> Self {
        Self {
            data_epoch: computed(move || meta.with(|m| m.data_epoch)),
            variables_epoch: computed(move || meta.with(|m| m.variables_epoch)),
            context_epoch: computed(move || meta.with(|m| m.context_epoch)),
            status: computed(move || resource.with(MutationResource::status)),
            paused: computed(move || meta.with(|m| m.paused)),
            failures: computed(move || meta.with(|m| m.failure_count)),
            submitted: computed(move || meta.with(|m| m.submitted_at)),
        }
    }
}

/// What the `use_mutation` hooks return. Its methods start the mutation and read its state.
pub struct Mutation<V: 'static, T: 'static, E: 'static = QueryError, C: 'static = ()> {
    id: u64,
    resource: Tracked<MutationResource<V, T, E>>,
    meta: Tracked<MutMeta<E>>,
    context: Tracked<Option<Rc<C>>>,
    fields: MFields,
    shared: Stored<Shared<V, T, E, C>>,
    owner: Owner,
}

impl<V, T, E, C> Clone for Mutation<V, T, E, C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<V, T, E, C> Copy for Mutation<V, T, E, C> {}

impl<V: 'static, T: 'static, E: 'static, C: 'static> AnyMutation for Mutation<V, T, E, C> {
    fn state(&self) -> MutationState {
        let (paused, submitted_at, failure_count) = self
            .meta
            .with_untracked(|m| (m.paused, m.submitted_at, m.failure_count));
        let (mutation_key, scope) = self
            .shared
            .with(|s| (s.options.mutation_key.clone(), s.options.scope.clone()));
        MutationState {
            status: self.resource.with_untracked(MutationResource::status),
            is_paused: paused,
            submitted_at,
            failure_count,
            mutation_key,
            scope,
        }
    }

    fn diagnostic(&self) -> MutationDiagnostic {
        MutationDiagnostic {
            key: self
                .shared
                .with(|s| s.options.mutation_key.as_ref().map(QueryKey::to_path)),
            status: self.resource.with_untracked(MutationResource::status),
            retry_count: self.resource.with_untracked(MutationResource::retry_count),
        }
    }
}

impl<V: Clone + 'static, T: 'static, E: 'static, C: 'static> Mutation<V, T, E, C> {
    /// Starts the mutation and returns at once. Read the result with `data` and `error`.
    pub fn mutate(&self, variables: V) {
        let mutation = *self;
        self.owner.run(|| {
            spawn(async move {
                let _ = mutation.run(variables, None, None).await;
            })
        });
    }

    /// The same as `mutate`, but copies the input from a reference.
    pub fn mutate_by_ref(&self, variables: &V) {
        self.mutate(variables.clone());
    }

    /// The same as `mutate`, but takes the input from an `Arc`.
    pub fn mutate_arc(&self, variables: Arc<V>) {
        self.mutate(Arc::unwrap_or_clone(variables));
    }

    /// Starts the mutation with callbacks for this call only.
    pub fn mutate_with(&self, variables: V, options: MutateOptions<V, T, E>) {
        let mutation = *self;
        self.owner.run(|| {
            spawn(async move {
                let _ = mutation.run(variables, Some(options), None).await;
            })
        });
    }

    /// Runs the mutation and waits for its own result, after all retries.
    ///
    /// Once it finishes, the result is always `Some(Ok(data))` or `Some(Err(error))`. It never returns `None` today. While the device is offline, or while another mutation in the same scope runs, it keeps waiting.
    pub async fn mutate_async(&self, variables: V) -> Option<Result<T, E>>
    where
        T: Clone,
        E: Clone,
    {
        self.run(variables, None, Some((dup_value::<T>, dup_value::<E>)))
            .await
    }

    fn generation_is(&self, generation: u64) -> bool {
        self.shared.with(|s| s.generation) == generation
    }

    async fn run(
        self,
        variables: V,
        per_call: Option<MutateOptions<V, T, E>>,
        dup: Option<Dup<T, E>>,
    ) -> Option<Result<T, E>> {
        let (generation, scope) = self.shared.with(|s| {
            s.generation += 1;
            s.in_flight += 1;
            (s.generation, s.options.scope.clone())
        });
        let now = now_ms();
        self.meta.update(|m| {
            m.submitted_at = now;
            m.failure_count = 0;
            m.failure_reason = None;
            m.paused = false;
        });
        query_client().touch();
        let own = self
            .execute(generation, now, scope.as_deref(), &variables, per_call, dup)
            .await;
        if let Some(scope) = scope.as_deref() {
            query_client().release_scope(scope);
        }
        let retire = self.shared.with(|s| {
            s.signals.retain(|(call, _)| *call != generation);
            s.in_flight -= 1;
            s.unmounted && s.in_flight == 0
        });
        query_client().touch();
        if retire {
            self.retire();
        }
        own
    }

    fn is_latest(&self, generation: u64) -> bool {
        self.generation_is(generation)
    }

    fn set_paused(&self, generation: u64, on: bool) {
        if self.is_latest(generation) {
            self.meta.update(|m| m.paused = on);
        }
    }

    fn call_state(
        &self,
        status: MutationStatus,
        is_paused: bool,
        submitted_at: u64,
        failure_count: u32,
    ) -> MutationState {
        let (mutation_key, scope) = self
            .shared
            .with(|s| (s.options.mutation_key.clone(), s.options.scope.clone()));
        MutationState {
            status,
            is_paused,
            submitted_at,
            failure_count,
            mutation_key,
            scope,
        }
    }

    async fn execute(
        &self,
        generation: u64,
        submitted_at: u64,
        scope: Option<&str>,
        variables: &V,
        per_call: Option<MutateOptions<V, T, E>>,
        dup: Option<Dup<T, E>>,
    ) -> Option<Result<T, E>> {
        let (mutator, retry, retry_delay, network, on_mutate) = self.shared.with(|s| {
            (
                s.mutator.clone(),
                s.options.retry.clone(),
                s.options.retry_delay.clone(),
                s.options.network,
                s.options.on_mutate.clone(),
            )
        });
        let context = on_mutate.as_ref().map(|f| Rc::new(f(variables)));
        let signal = QuerySignal::new();
        self.shared
            .with(|s| s.signals.push((generation, signal.clone())));
        if self.is_latest(generation) {
            let shown = context.clone();
            batch(|| {
                self.context.update(|c| *c = shown);
                self.meta.update(|m| {
                    m.context_epoch += 1;
                    m.variables_epoch += 1;
                });
                self.resource.update(|r| r.begin(variables.clone()));
            });
            query_client().touch();
        }
        let started = self.call_state(MutationStatus::Loading, false, submitted_at, 0);
        query_client().notify_mutation(&started, MutationEvent::Mutate);
        if let Some(scope) = scope {
            let mut waiting = false;
            poll_fn(|cx| match query_client().poll_scope(scope, cx.waker()) {
                Poll::Ready(()) => Poll::Ready(()),
                Poll::Pending => {
                    if !waiting {
                        waiting = true;
                        self.set_paused(generation, true);
                        query_client().touch();
                    }
                    Poll::Pending
                }
            })
            .await;
            if waiting {
                self.set_paused(generation, false);
            }
        }
        let mut failures = 0_u32;
        let outcome: Result<T, E> = loop {
            let pause = !online_manager().is_online()
                && match network {
                    NetworkMode::Online => true,
                    NetworkMode::OfflineFirst => failures > 0,
                    NetworkMode::Always => false,
                };
            if pause {
                self.set_paused(generation, true);
                query_client().touch();
                wait_online(true).await;
                self.set_paused(generation, false);
            }
            match mutator(variables.clone(), signal.clone()).await {
                Ok(data) => break Ok(data),
                Err(error) => {
                    failures += 1;
                    if retry.should_retry(failures - 1) {
                        let delay = match &retry_delay {
                            Some(f) => f(failures - 1, &error),
                            None => Duration::from_millis(retry.delay_for_attempt(failures - 1)),
                        };
                        if self.is_latest(generation) {
                            let mut slot = Some(error);
                            batch(|| {
                                self.resource.update(|r| {
                                    r.increment_retry();
                                    r.prepare_retry();
                                });
                                self.meta.update(|m| {
                                    m.failure_count = failures;
                                    m.failure_reason = slot.take();
                                });
                            });
                        }
                        timer(delay).await;
                        continue;
                    }
                    break Err(error);
                }
            }
        };

        let own = match (&outcome, dup) {
            (Ok(data), Some((copy, _))) => Some(Ok(copy(data))),
            (Err(error), Some((_, copy))) => Some(Err(copy(error))),
            _ => None,
        };
        let per_call =
            per_call.filter(|_| self.is_latest(generation) && self.shared.with(|s| !s.unmounted));
        let (on_success, on_success_ctx, on_error, on_error_ctx, prefixes) =
            self.shared.with(|s| {
                (
                    s.options.on_success.clone(),
                    s.options.on_success_ctx.clone(),
                    s.options.on_error.clone(),
                    s.options.on_error_ctx.clone(),
                    s.options.invalidates.clone(),
                )
            });
        let succeeded = outcome.is_ok();
        match outcome {
            Ok(data) => {
                if let Some(on_success) = on_success {
                    on_success(&data, variables);
                }
                if let (Some(hook), Some(c)) = (on_success_ctx, context.as_deref()) {
                    hook(&data, variables, c);
                }
                if let Some(call) = per_call.as_ref().and_then(|p| p.on_success.clone()) {
                    call(&data, variables);
                }
                if self.is_latest(generation) {
                    batch(|| {
                        self.resource.update(|r| r.complete_success(data));
                        self.meta.update(|m| {
                            m.data_epoch += 1;
                            m.failure_count = failures;
                            m.failure_reason = None;
                        });
                    });
                }
                let client = query_client();
                for prefix in prefixes {
                    client.invalidate(prefix);
                }
            }
            Err(error) => {
                if let Some(on_error) = on_error {
                    on_error(&error, variables);
                }
                if let (Some(hook), Some(c)) = (on_error_ctx, context.as_deref()) {
                    hook(&error, variables, c);
                }
                if let Some(call) = per_call.as_ref().and_then(|p| p.on_error.clone()) {
                    call(&error, variables);
                }
                if self.is_latest(generation) {
                    batch(|| {
                        self.resource.update(|r| r.complete_failure(error));
                        self.meta.update(|m| {
                            m.data_epoch += 1;
                            m.failure_count = failures;
                            m.failure_reason = None;
                        });
                    });
                }
            }
        }
        let (on_settled, on_settled_ctx) = self.shared.with(|s| {
            (
                s.options.on_settled.clone(),
                s.options.on_settled_ctx.clone(),
            )
        });
        if let Some(on_settled) = on_settled {
            on_settled(variables);
        }
        if let (Some(hook), Some(c)) = (on_settled_ctx, context.as_deref()) {
            hook(variables, c);
        }
        if let Some(call) = per_call.as_ref().and_then(|p| p.on_settled.clone()) {
            call(variables);
        }
        let (status, outcome_event) = if succeeded {
            (MutationStatus::Success, MutationEvent::Success)
        } else {
            (MutationStatus::Failure, MutationEvent::Error)
        };
        let state = self.call_state(status, false, submitted_at, failures);
        query_client().notify_mutation(&state, outcome_event);
        query_client().notify_mutation(&state, MutationEvent::Settled);
        query_client().touch();
        own
    }

    fn retire(&self) {
        let gc = self.shared.with(|s| s.options.gc);
        schedule_retire(self.id, self.owner, gc);
    }

    /// Returns the state of the latest run.
    pub fn status(&self) -> MutationStatus {
        self.fields.status.get()
    }

    /// Returns `true` while the latest run is not finished.
    pub fn is_loading(&self) -> bool {
        self.fields.status.get() == MutationStatus::Loading
    }

    /// The same as `is_loading`.
    pub fn is_pending(&self) -> bool {
        self.is_loading()
    }

    /// Returns `true` before the first run and after `reset`.
    pub fn is_idle(&self) -> bool {
        self.fields.status.get() == MutationStatus::Idle
    }

    /// Returns `true` when the latest run succeeded.
    pub fn is_success(&self) -> bool {
        self.fields.status.get() == MutationStatus::Success
    }

    /// Returns `true` when the latest run failed.
    pub fn is_failure(&self) -> bool {
        self.fields.status.get() == MutationStatus::Failure
    }

    /// Returns `true` while it waits for a connection or for another mutation in its scope.
    pub fn is_paused(&self) -> bool {
        self.fields.paused.get()
    }

    /// Returns the result of the last successful run. It stays while a new run is pending, and is `None` after a failure or `reset`.
    pub fn data(&self) -> Option<T>
    where
        T: Clone,
    {
        self.fields.data_epoch.get();
        self.resource.with_untracked(|r| r.data().cloned())
    }

    /// Returns the error of the latest run, if it failed.
    ///
    /// # Panics
    ///
    /// When `throw_on_error` is on and the latest run failed.
    pub fn error(&self) -> Option<E>
    where
        E: Clone,
    {
        self.fields.data_epoch.get();
        if let Some(message) = self.shared.with(|s| s.options.throw)
            && let Some(text) = self.resource.with_untracked(|r| r.error().map(message))
        {
            panic!("{text}");
        }
        self.resource.with_untracked(|r| r.error().cloned())
    }

    /// Returns how many attempts of the latest run failed.
    pub fn failure_count(&self) -> u32 {
        self.fields.failures.get()
    }

    /// Returns the error of the last failed attempt, also while a retry runs.
    pub fn failure_reason(&self) -> Option<E>
    where
        E: Clone,
    {
        self.fields.failures.get();
        self.fields.data_epoch.get();
        if let Some(reason) = self.meta.with_untracked(|m| m.failure_reason.clone()) {
            return Some(reason);
        }
        if self.is_failure() {
            return self.resource.with_untracked(|r| r.error().cloned());
        }
        None
    }

    /// Returns when the latest run started, in Unix milliseconds.
    pub fn submitted_at(&self) -> u64 {
        self.fields.submitted.get()
    }

    /// Returns the value that `on_mutate` made for the latest run.
    pub fn context(&self) -> Option<C>
    where
        C: Clone,
    {
        self.fields.context_epoch.get();
        self.context.with_untracked(|c| c.as_deref().cloned())
    }

    /// Returns the input of the latest run.
    pub fn variables(&self) -> Option<V>
    where
        V: Clone,
    {
        self.fields.variables_epoch.get();
        self.resource.with_untracked(|r| r.variables().cloned())
    }

    /// Clears the result, the error, and the input. It also sets the cancel signal of running calls, but it does not stop them.
    pub fn reset(&self) {
        let signals = self.shared.with(|s| {
            s.generation += 1;
            s.signals.clone()
        });
        for (_, signal) in signals {
            signal.cancel();
        }
        batch(|| self.reset_cells());
        query_client().touch();
    }

    fn reset_cells(&self) {
        self.resource.update(MutationResource::reset);
        self.meta.update(|m| {
            let (data, variables, context) = (m.data_epoch, m.variables_epoch, m.context_epoch);
            *m = MutMeta {
                data_epoch: data + 1,
                variables_epoch: variables + 1,
                context_epoch: context + 1,
                ..MutMeta::default()
            };
        });
        self.context.update(|c| *c = None);
        query_client().touch();
    }
}

/// Sends a change to your server, such as a save or a delete, with default options.
pub fn use_mutation<V, T, E, F, Fut>(mutator: F) -> Mutation<V, T, E>
where
    V: Clone + 'static,
    T: 'static,
    E: 'static,
    F: Fn(V, QuerySignal) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    use_mutation_with(MutationOptions::default(), mutator)
}

/// Sends a change to your server, with `MutationOptions`.
pub fn use_mutation_with<V, T, E, F, Fut>(
    options: MutationOptions<V, T, E>,
    mutator: F,
) -> Mutation<V, T, E>
where
    V: Clone + 'static,
    T: 'static,
    E: 'static,
    F: Fn(V, QuerySignal) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    use_mutation_with_context(options, mutator)
}

/// Sends a change with options that use `on_mutate`. The value from `on_mutate` reaches your other callbacks, for example to undo an early screen update.
pub fn use_mutation_with_context<V, T, E, C, F, Fut>(
    options: MutationOptions<V, T, E, C>,
    mutator: F,
) -> Mutation<V, T, E, C>
where
    V: Clone + 'static,
    T: 'static,
    E: 'static,
    C: 'static,
    F: Fn(V, QuerySignal) -> Fut + 'static,
    Fut: Future<Output = Result<T, E>> + 'static,
{
    let client: QueryClient = query_client();
    let mut options = options;
    if let Some(key) = options.mutation_key.clone()
        && let Some(defaults) = client.mutation_defaults_for(&key)
    {
        if !options.retry_set
            && let Some(retry) = defaults.retry
        {
            options.retry = retry;
        }
        if !options.network_set
            && let Some(network) = defaults.network_mode
        {
            options.network = network;
        }
        if !options.gc_set
            && let Some(gc) = defaults.gc_time
        {
            options.gc = gc;
        }
    }
    let mutator: Mutator<V, T, E> =
        Rc::new(move |variables, signal| Box::pin(mutator(variables, signal)));
    let retry = options.retry.clone();
    let id = client.next_mutation_id();
    let (owner, (resource, meta, context, fields, shared)) = create_root(|| {
        let resource = Tracked::new(MutationResource::<V, T, E>::new(retry));
        let meta = Tracked::new(MutMeta::default());
        (
            resource,
            meta,
            Tracked::new(None::<Rc<C>>),
            MFields::new(resource, meta),
            stored(Shared {
                mutator,
                options,
                generation: 0,
                in_flight: 0,
                unmounted: false,
                signals: Vec::new(),
            }),
        )
    });
    let mutation = Mutation {
        id,
        resource,
        meta,
        context,
        fields,
        shared,
        owner,
    };
    client.register_mutation(id, Rc::new(mutation));
    cleanup(move || {
        let idle = shared.with(|s| {
            s.unmounted = true;
            s.in_flight == 0
        });
        if idle {
            let gc = shared.with(|s| s.options.gc);
            schedule_retire(id, owner, gc);
        }
    });
    mutation
}

fn schedule_retire(id: u64, owner: Owner, gc: Duration) {
    Owner::detached().run(|| {
        nsh_core::element::set_timeout(gc, move || {
            query_client().unregister_mutation(id);
            owner.dispose();
        })
    });
}
