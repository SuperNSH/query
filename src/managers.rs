use std::future::poll_fn;
use std::task::Poll;

use nsh_core::element::{Lifecycle, lifecycle};
use nsh_core::prelude::*;

use crate::client::query_client;

#[derive(Clone, Copy, Default, PartialEq)]
struct Connectivity {
    offline: bool,
}

/// Tells you whether the app is in the foreground.
#[derive(Clone, Copy, Debug, Default)]
pub struct FocusManager;

/// Returns the app-wide `FocusManager`.
pub fn focus_manager() -> FocusManager {
    FocusManager
}

impl FocusManager {
    /// Returns `false` only while the app is in the background.
    pub fn is_focused(&self) -> bool {
        lifecycle() != Lifecycle::Background
    }
}

/// Holds whether the device is online. Queries pause while it says offline. nsh-query does not watch the network by itself, so pass each change to `set_online`. On Linux, NSH 0.11.1 does not report the network status, so `network().online()` is always `true` there.
#[derive(Clone, Copy, Debug, Default)]
pub struct OnlineManager;

/// Returns the app-wide `OnlineManager`.
pub fn online_manager() -> OnlineManager {
    OnlineManager
}

impl OnlineManager {
    /// Returns the last value you set. It starts as `true`.
    pub fn is_online(&self) -> bool {
        !global::<Connectivity>().get().offline
    }

    /// Tells nsh-query about a connection change. Paused requests continue when you pass `true`.
    pub fn set_online(&self, online: bool) {
        let state = global::<Connectivity>();
        if state.get_untracked().offline == !online {
            return;
        }
        state.set(Connectivity { offline: !online });
        if online {
            query_client().wake_online_waiters();
        }
    }
}

pub(crate) async fn wait_online(resumable: bool) {
    let resumes = query_client().resume_count();
    poll_fn(|cx| {
        let resumed = resumable && query_client().resume_count() != resumes;
        if online_manager().is_online() || resumed {
            Poll::Ready(())
        } else {
            query_client().add_online_waiter(cx.waker().clone());
            Poll::Pending
        }
    })
    .await
}
