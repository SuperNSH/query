use std::rc::Rc;
use std::time::Duration;

use gpui_query::{
    CachePolicy, NetworkMode, QueryError, QueryKey, QuerySignal, RefetchTrigger, RequestPolicy,
    RetryPolicy,
};
use nsh_core::JsonValue;

/// What your fetcher receives on every call.
#[derive(Clone, Debug)]
pub struct QueryContext {
    /// The key being loaded. Read request parameters from it.
    pub key: QueryKey,
    /// Tells you when the request was cancelled. Check `signal.is_cancelled()` before and after slow work.
    pub signal: QuerySignal,
    /// The JSON value you set with `meta`, if any.
    pub meta: Option<JsonValue>,
    /// The client that runs this fetch.
    pub client: crate::client::QueryClient,
    /// `Next` or `Previous` for an infinite query, and `None` for other queries.
    pub direction: Option<PageDirection>,
}

/// Which way an infinite query is loading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageDirection {
    /// Loading a later page.
    Next,
    /// Loading an earlier page.
    Previous,
}

const SET_CACHE: u32 = 1 << 0;
const SET_RETRY: u32 = 1 << 1;
const SET_REQUEST: u32 = 1 << 2;
const SET_GC: u32 = 1 << 3;
const SET_REFETCH_INTERVAL: u32 = 1 << 4;
const SET_REFETCH_INTERVAL_FN: u32 = 1 << 5;
const SET_REFETCH_INTERVAL_IN_BACKGROUND: u32 = 1 << 6;
const SET_REFETCH_ON_FOREGROUND: u32 = 1 << 7;
const SET_REFETCH_ON_MOUNT: u32 = 1 << 8;
const SET_REFETCH_ON_RECONNECT: u32 = 1 << 9;
const SET_RETRY_ON_MOUNT: u32 = 1 << 10;
const SET_NETWORK_MODE: u32 = 1 << 11;
const SET_INITIAL_DATA_UPDATED_AT: u32 = 1 << 12;
const SET_KEEP_PREVIOUS_DATA: u32 = 1 << 13;
const SET_SUBSCRIBED: u32 = 1 << 14;
const SET_META: u32 = 1 << 15;
const SET_ENABLED: u32 = 1 << 16;

/// Settings for one query, such as how long data stays fresh and when it reloads.
#[derive(Clone)]
pub struct QueryOptions {
    /// How long data stays fresh. Default: 60 seconds.
    pub cache: CachePolicy,
    /// How often a failed load is tried again. Default: 3 retries, waiting 1, 2, then 4 seconds.
    pub retry: RetryPolicy,
    /// What happens when a load starts while another one runs. Default: `RequestPolicy::IgnoreWhileLoading`.
    pub request: RequestPolicy,
    /// How long unused data stays in memory. Default: 5 minutes.
    pub gc: Duration,
    /// How often to reload on a timer. Default: `None`, no timer.
    pub refetch_interval: Option<Duration>,
    /// Whether to reload when the app returns from the background. Default: `RefetchTrigger::IfStale`.
    pub refetch_on_foreground: RefetchTrigger,
    pub(crate) enabled: Option<Rc<dyn Fn() -> bool>>,
    pub(crate) refetch_interval_fn: Option<Rc<dyn Fn() -> Option<Duration>>>,
    pub(crate) refetch_interval_in_background: bool,
    pub(crate) refetch_on_mount: RefetchTrigger,
    pub(crate) refetch_on_reconnect: RefetchTrigger,
    pub(crate) retry_on_mount: bool,
    pub(crate) network_mode: NetworkMode,
    pub(crate) initial_data_updated_at: Option<u64>,
    pub(crate) keep_previous_data: bool,
    pub(crate) meta: Option<JsonValue>,
    pub(crate) subscribed: bool,
    pub(crate) set: u32,
}

impl Default for QueryOptions {
    fn default() -> Self {
        Self {
            cache: CachePolicy::default(),
            retry: RetryPolicy::default(),
            request: RequestPolicy::IgnoreWhileLoading,
            gc: Duration::from_secs(300),
            refetch_interval: None,
            refetch_on_foreground: RefetchTrigger::IfStale,
            enabled: None,
            refetch_interval_fn: None,
            refetch_interval_in_background: false,
            refetch_on_mount: RefetchTrigger::IfStale,
            refetch_on_reconnect: RefetchTrigger::IfStale,
            retry_on_mount: true,
            network_mode: NetworkMode::Online,
            initial_data_updated_at: None,
            keep_previous_data: false,
            meta: None,
            subscribed: true,
            set: 0,
        }
    }
}

impl QueryOptions {
    /// Creates options with every default listed here.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets how long data stays fresh with a `CachePolicy`. Default: `CachePolicy::Ttl` of 60 seconds.
    pub fn cache(mut self, policy: CachePolicy) -> Self {
        self.cache = policy;
        self.set |= SET_CACHE;
        self
    }

    /// Sets how long data stays fresh. Fresh data is shown without a reload. Default: 60 seconds.
    pub fn ttl(self, ttl: Duration) -> Self {
        self.cache(CachePolicy::Ttl {
            ttl_ms: ttl.as_millis() as u64,
        })
    }

    /// The same as `ttl`, under the name TanStack Query uses. Default: 60 seconds.
    pub fn stale_time(self, stale: Duration) -> Self {
        self.ttl(stale)
    }

    /// Data is fresh for `ttl`. For `stale` more after that, old data still shows while a new load runs. Default: not used.
    pub fn stale_while_revalidate(self, ttl: Duration, stale: Duration) -> Self {
        self.cache(CachePolicy::StaleWhileRevalidate {
            ttl_ms: ttl.as_millis() as u64,
            stale_ms: stale.as_millis() as u64,
        })
    }

    /// Sets how often a failed load is tried again. Default: 3 retries, waiting 1, 2, then 4 seconds.
    pub fn retry(mut self, policy: RetryPolicy) -> Self {
        self.retry = policy;
        self.set |= SET_RETRY;
        self
    }

    /// Sets what happens when a load starts while another one runs. Default: `RequestPolicy::IgnoreWhileLoading`, which drops the new one.
    pub fn request(mut self, policy: RequestPolicy) -> Self {
        self.request = policy;
        self.set |= SET_REQUEST;
        self
    }

    /// Sets how long data stays in memory after the last screen stops using it. Default: 5 minutes.
    pub fn gc(mut self, after: Duration) -> Self {
        self.gc = after;
        self.set |= SET_GC;
        self
    }

    /// The same as `gc`, under the name TanStack Query uses. Default: 5 minutes.
    pub fn gc_time(self, after: Duration) -> Self {
        self.gc(after)
    }

    /// Reloads on a fixed timer while the query is enabled. Default: no timer.
    pub fn refetch_interval(mut self, every: Duration) -> Self {
        self.refetch_interval = Some(every);
        self.set |= SET_REFETCH_INTERVAL;
        self
    }

    /// Reloads on a timer whose delay you compute each time. Return `None` to stop the timer. Default: no timer.
    pub fn refetch_interval_fn(mut self, every: impl Fn() -> Option<Duration> + 'static) -> Self {
        self.refetch_interval_fn = Some(Rc::new(every));
        self.set |= SET_REFETCH_INTERVAL_FN;
        self
    }

    /// Keeps the reload timer running while the app is in the background. Default: `false`.
    pub fn refetch_interval_in_background(mut self, on: bool) -> Self {
        self.refetch_interval_in_background = on;
        self.set |= SET_REFETCH_INTERVAL_IN_BACKGROUND;
        self
    }

    /// Sets whether to reload when the app returns from the background. Default: `RefetchTrigger::IfStale`.
    pub fn refetch_on_foreground(mut self, trigger: RefetchTrigger) -> Self {
        self.refetch_on_foreground = trigger;
        self.set |= SET_REFETCH_ON_FOREGROUND;
        self
    }

    /// The same as `refetch_on_foreground`, under the name TanStack Query uses. Default: `RefetchTrigger::IfStale`.
    pub fn refetch_on_window_focus(self, trigger: RefetchTrigger) -> Self {
        self.refetch_on_foreground(trigger)
    }

    /// Sets whether to reload when a screen starts using data that is already cached. Default: `RefetchTrigger::IfStale`.
    pub fn refetch_on_mount(mut self, trigger: RefetchTrigger) -> Self {
        self.refetch_on_mount = trigger;
        self.set |= SET_REFETCH_ON_MOUNT;
        self
    }

    /// Sets whether to reload when the device comes back online. Default: `RefetchTrigger::IfStale`.
    pub fn refetch_on_reconnect(mut self, trigger: RefetchTrigger) -> Self {
        self.refetch_on_reconnect = trigger;
        self.set |= SET_REFETCH_ON_RECONNECT;
        self
    }

    /// Loads again when a screen opens on a query that failed and has no data. Default: `true`.
    pub fn retry_on_mount(mut self, on: bool) -> Self {
        self.retry_on_mount = on;
        self.set |= SET_RETRY_ON_MOUNT;
        self
    }

    /// Sets what the query does while the device is offline. Default: `NetworkMode::Online`, which waits for a connection.
    pub fn network_mode(mut self, mode: NetworkMode) -> Self {
        self.network_mode = mode;
        self.set |= SET_NETWORK_MODE;
        self
    }

    /// Sets how old your `initial_data` is, in Unix milliseconds. Default: the time the query is created.
    pub fn initial_data_updated_at(mut self, at_ms: u64) -> Self {
        self.initial_data_updated_at = Some(at_ms);
        self.set |= SET_INITIAL_DATA_UPDATED_AT;
        self
    }

    /// Shows the data of the last key while a new key loads. Default: off.
    pub fn keep_previous_data(mut self) -> Self {
        self.keep_previous_data = true;
        self.set |= SET_KEEP_PREVIOUS_DATA;
        self
    }

    /// Pass `false` to read cached data without starting a load. Default: `true`.
    pub fn subscribed(mut self, on: bool) -> Self {
        self.subscribed = on;
        self.set |= SET_SUBSCRIBED;
        self
    }

    /// Adds a JSON value that your fetcher can read from `QueryContext::meta`. Default: none.
    pub fn meta(mut self, meta: JsonValue) -> Self {
        self.meta = Some(meta);
        self.set |= SET_META;
        self
    }

    /// Loads only while your function returns `true`. Use it to wait for a value the request needs. Default: always enabled.
    pub fn enabled(mut self, when: impl Fn() -> bool + 'static) -> Self {
        self.enabled = Some(Rc::new(when));
        self.set |= SET_ENABLED;
        self
    }

    pub(crate) fn chosen_cache(&self) -> Option<CachePolicy> {
        (self.set & SET_CACHE != 0 || self.cache != QueryOptions::default().cache)
            .then_some(self.cache)
    }

    pub(crate) fn over(mut self, base: &QueryOptions) -> Self {
        let d = QueryOptions::default();
        if self.set & SET_CACHE == 0 && self.cache == d.cache {
            self.cache = base.cache;
        }
        if self.set & SET_RETRY == 0 && self.retry == d.retry {
            self.retry = base.retry.clone();
        }
        if self.set & SET_REQUEST == 0 && self.request == d.request {
            self.request = base.request;
        }
        if self.set & SET_GC == 0 && self.gc == d.gc {
            self.gc = base.gc;
        }
        if self.set & SET_REFETCH_INTERVAL == 0 && self.refetch_interval == d.refetch_interval {
            self.refetch_interval = base.refetch_interval;
        }
        if self.set & SET_REFETCH_ON_FOREGROUND == 0
            && self.refetch_on_foreground == d.refetch_on_foreground
        {
            self.refetch_on_foreground = base.refetch_on_foreground;
        }
        if self.set & SET_ENABLED == 0 {
            self.enabled = base.enabled.clone();
        }
        if self.set & SET_REFETCH_INTERVAL_FN == 0 {
            self.refetch_interval_fn = base.refetch_interval_fn.clone();
        }
        if self.set & SET_REFETCH_INTERVAL_IN_BACKGROUND == 0 {
            self.refetch_interval_in_background = base.refetch_interval_in_background;
        }
        if self.set & SET_REFETCH_ON_MOUNT == 0 {
            self.refetch_on_mount = base.refetch_on_mount;
        }
        if self.set & SET_REFETCH_ON_RECONNECT == 0 {
            self.refetch_on_reconnect = base.refetch_on_reconnect;
        }
        if self.set & SET_RETRY_ON_MOUNT == 0 {
            self.retry_on_mount = base.retry_on_mount;
        }
        if self.set & SET_NETWORK_MODE == 0 {
            self.network_mode = base.network_mode;
        }
        if self.set & SET_INITIAL_DATA_UPDATED_AT == 0 {
            self.initial_data_updated_at = base.initial_data_updated_at;
        }
        if self.set & SET_KEEP_PREVIOUS_DATA == 0 {
            self.keep_previous_data = base.keep_previous_data;
        }
        if self.set & SET_META == 0 {
            self.meta = base.meta.clone();
        }
        if self.set & SET_SUBSCRIBED == 0 {
            self.subscribed = base.subscribed;
        }
        self.set |= base.set;
        self
    }
}

pub(crate) type RetryIf<E> = Rc<dyn Fn(u32, &E) -> bool>;

pub(crate) type RetryDelay<E> = Rc<dyn Fn(u32, &E) -> Duration>;

pub(crate) type DataEqual<T> = Rc<dyn Fn(&T, &T) -> bool>;

pub(crate) type Placeholder<T> = Rc<dyn Fn(Option<&T>) -> Option<T>>;

pub(crate) struct Persister<T> {
    #[cfg_attr(not(feature = "persist"), allow(dead_code))]
    pub(crate) ser: fn(&T) -> Option<JsonValue>,
    pub(crate) de: fn(JsonValue) -> Option<T>,
}

impl<T> Clone for Persister<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Persister<T> {}

/// `QueryOptions` plus the settings that need your data and error types.
pub struct QueryConfig<T: 'static, E: 'static = QueryError> {
    /// The untyped settings. Default: `QueryOptions::new()`.
    pub options: QueryOptions,
    pub(crate) initial_data: Option<Rc<dyn Fn() -> T>>,
    pub(crate) placeholder_data: Option<Placeholder<T>>,
    pub(crate) retry_if: Option<RetryIf<E>>,
    pub(crate) retry_delay: Option<RetryDelay<E>>,
    pub(crate) persist: Option<Persister<T>>,
    pub(crate) equal: Option<DataEqual<T>>,
    pub(crate) throw: Option<fn(&E) -> String>,
}

impl<T, E> Clone for QueryConfig<T, E> {
    fn clone(&self) -> Self {
        Self {
            options: self.options.clone(),
            initial_data: self.initial_data.clone(),
            placeholder_data: self.placeholder_data.clone(),
            retry_if: self.retry_if.clone(),
            retry_delay: self.retry_delay.clone(),
            persist: self.persist,
            equal: self.equal.clone(),
            throw: self.throw,
        }
    }
}

impl<T, E> Default for QueryConfig<T, E> {
    fn default() -> Self {
        Self::from(QueryOptions::default())
    }
}

impl<T, E> From<QueryOptions> for QueryConfig<T, E> {
    fn from(options: QueryOptions) -> Self {
        Self {
            options,
            initial_data: None,
            placeholder_data: None,
            retry_if: None,
            retry_delay: None,
            persist: None,
            equal: None,
            throw: None,
        }
    }
}

impl<T: 'static, E: 'static> QueryConfig<T, E> {
    /// Creates a config with every default. To start from options, use `QueryConfig::from(options)`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Decides after each failure whether to try again. It gets the number of earlier failures and the error, and it replaces the retry count. Default: not set, so `retry` decides.
    pub fn retry_if(mut self, retry: impl Fn(u32, &E) -> bool + 'static) -> Self {
        self.retry_if = Some(Rc::new(retry));
        self
    }

    /// Sets the wait before each retry from the number of earlier failures and the error. Default: not set, so `retry` decides.
    pub fn retry_delay(mut self, delay: impl Fn(u32, &E) -> Duration + 'static) -> Self {
        self.retry_delay = Some(Rc::new(delay));
        self
    }

    /// Puts a value in the cache when the query is created, so the first screen has data. Default: none.
    pub fn initial_data(mut self, initial: impl Fn() -> T + 'static) -> Self {
        self.initial_data = Some(Rc::new(initial));
        self
    }

    /// Shows a value while the first load runs, without caching it. Your function gets the data of the last key, if any. Default: none.
    pub fn placeholder_data(
        mut self,
        placeholder: impl Fn(Option<&T>) -> Option<T> + 'static,
    ) -> Self {
        self.placeholder_data = Some(Rc::new(placeholder));
        self
    }

    /// Skips screen updates when your function says the old and new data are equal. Default: every load updates the screen.
    pub fn structural_sharing(mut self, equal: impl Fn(&T, &T) -> bool + 'static) -> Self {
        self.equal = Some(Rc::new(equal));
        self
    }

    /// Makes `Query::data`, `Query::with`, `Query::select`, and `Query::error` panic with the error after a failed load. Catch it with `catch_error`. Web builds and builds with `panic = "abort"` cannot catch it, so the app stops. Default: off.
    pub fn throw_on_error(mut self) -> Self
    where
        E: std::fmt::Debug,
    {
        self.throw = Some(|error: &E| format!("{error:?}"));
        self
    }

    /// Lets the persistence functions save this query. Your data type must support `serde`. Default: off, so the query is not saved.
    #[cfg(feature = "persist")]
    pub fn persist(mut self) -> Self
    where
        T: serde::Serialize + serde::de::DeserializeOwned,
    {
        self.persist = Some(Persister {
            ser: |value| serde_json::to_value(value).ok(),
            de: |value| serde_json::from_value(value).ok(),
        });
        self
    }
}

/// Default settings for all mutations whose key starts with a prefix. Pass it to `QueryClient::set_mutation_defaults`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MutationDefaults {
    /// How often a failed mutation is tried again. Default: `None`, which keeps no retries.
    pub retry: Option<RetryPolicy>,
    /// What mutations do while the device is offline. Default: `None`, which keeps `NetworkMode::Online`.
    pub network_mode: Option<NetworkMode>,
    /// How long a finished mutation stays listed after its screen closes. Default: `None`, which keeps 5 minutes.
    pub gc_time: Option<Duration>,
}
