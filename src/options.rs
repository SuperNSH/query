use std::rc::Rc;
use std::time::Duration;

use gpui_query::{
    CachePolicy, NetworkMode, QueryError, QueryKey, QuerySignal, RefetchTrigger, RequestPolicy,
    RetryPolicy,
};
use nsh_core::JsonValue;

#[derive(Clone, Debug)]
pub struct QueryContext {
    pub key: QueryKey,
    pub signal: QuerySignal,
    pub meta: Option<JsonValue>,
    pub client: crate::client::QueryClient,
    pub direction: Option<PageDirection>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageDirection {
    Next,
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

#[derive(Clone)]
pub struct QueryOptions {
    pub cache: CachePolicy,
    pub retry: RetryPolicy,
    pub request: RequestPolicy,
    pub gc: Duration,
    pub refetch_interval: Option<Duration>,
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
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cache(mut self, policy: CachePolicy) -> Self {
        self.cache = policy;
        self.set |= SET_CACHE;
        self
    }

    pub fn ttl(self, ttl: Duration) -> Self {
        self.cache(CachePolicy::Ttl {
            ttl_ms: ttl.as_millis() as u64,
        })
    }

    pub fn stale_time(self, stale: Duration) -> Self {
        self.ttl(stale)
    }

    pub fn stale_while_revalidate(self, ttl: Duration, stale: Duration) -> Self {
        self.cache(CachePolicy::StaleWhileRevalidate {
            ttl_ms: ttl.as_millis() as u64,
            stale_ms: stale.as_millis() as u64,
        })
    }

    pub fn retry(mut self, policy: RetryPolicy) -> Self {
        self.retry = policy;
        self.set |= SET_RETRY;
        self
    }

    pub fn request(mut self, policy: RequestPolicy) -> Self {
        self.request = policy;
        self.set |= SET_REQUEST;
        self
    }

    pub fn gc(mut self, after: Duration) -> Self {
        self.gc = after;
        self.set |= SET_GC;
        self
    }

    pub fn gc_time(self, after: Duration) -> Self {
        self.gc(after)
    }

    pub fn refetch_interval(mut self, every: Duration) -> Self {
        self.refetch_interval = Some(every);
        self.set |= SET_REFETCH_INTERVAL;
        self
    }

    pub fn refetch_interval_fn(mut self, every: impl Fn() -> Option<Duration> + 'static) -> Self {
        self.refetch_interval_fn = Some(Rc::new(every));
        self.set |= SET_REFETCH_INTERVAL_FN;
        self
    }

    pub fn refetch_interval_in_background(mut self, on: bool) -> Self {
        self.refetch_interval_in_background = on;
        self.set |= SET_REFETCH_INTERVAL_IN_BACKGROUND;
        self
    }

    pub fn refetch_on_foreground(mut self, trigger: RefetchTrigger) -> Self {
        self.refetch_on_foreground = trigger;
        self.set |= SET_REFETCH_ON_FOREGROUND;
        self
    }

    pub fn refetch_on_window_focus(self, trigger: RefetchTrigger) -> Self {
        self.refetch_on_foreground(trigger)
    }

    pub fn refetch_on_mount(mut self, trigger: RefetchTrigger) -> Self {
        self.refetch_on_mount = trigger;
        self.set |= SET_REFETCH_ON_MOUNT;
        self
    }

    pub fn refetch_on_reconnect(mut self, trigger: RefetchTrigger) -> Self {
        self.refetch_on_reconnect = trigger;
        self.set |= SET_REFETCH_ON_RECONNECT;
        self
    }

    pub fn retry_on_mount(mut self, on: bool) -> Self {
        self.retry_on_mount = on;
        self.set |= SET_RETRY_ON_MOUNT;
        self
    }

    pub fn network_mode(mut self, mode: NetworkMode) -> Self {
        self.network_mode = mode;
        self.set |= SET_NETWORK_MODE;
        self
    }

    pub fn initial_data_updated_at(mut self, at_ms: u64) -> Self {
        self.initial_data_updated_at = Some(at_ms);
        self.set |= SET_INITIAL_DATA_UPDATED_AT;
        self
    }

    pub fn keep_previous_data(mut self) -> Self {
        self.keep_previous_data = true;
        self.set |= SET_KEEP_PREVIOUS_DATA;
        self
    }

    pub fn subscribed(mut self, on: bool) -> Self {
        self.subscribed = on;
        self.set |= SET_SUBSCRIBED;
        self
    }

    pub fn meta(mut self, meta: JsonValue) -> Self {
        self.meta = Some(meta);
        self.set |= SET_META;
        self
    }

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

pub struct QueryConfig<T: 'static, E: 'static = QueryError> {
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
    pub fn new() -> Self {
        Self::default()
    }

    pub fn retry_if(mut self, retry: impl Fn(u32, &E) -> bool + 'static) -> Self {
        self.retry_if = Some(Rc::new(retry));
        self
    }

    pub fn retry_delay(mut self, delay: impl Fn(u32, &E) -> Duration + 'static) -> Self {
        self.retry_delay = Some(Rc::new(delay));
        self
    }

    pub fn initial_data(mut self, initial: impl Fn() -> T + 'static) -> Self {
        self.initial_data = Some(Rc::new(initial));
        self
    }

    pub fn placeholder_data(
        mut self,
        placeholder: impl Fn(Option<&T>) -> Option<T> + 'static,
    ) -> Self {
        self.placeholder_data = Some(Rc::new(placeholder));
        self
    }

    pub fn structural_sharing(mut self, equal: impl Fn(&T, &T) -> bool + 'static) -> Self {
        self.equal = Some(Rc::new(equal));
        self
    }

    pub fn throw_on_error(mut self) -> Self
    where
        E: std::fmt::Debug,
    {
        self.throw = Some(|error: &E| format!("{error:?}"));
        self
    }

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

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MutationDefaults {
    pub retry: Option<RetryPolicy>,
    pub network_mode: Option<NetworkMode>,
    pub gc_time: Option<Duration>,
}
