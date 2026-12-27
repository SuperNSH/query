use std::future::poll_fn;
use std::task::Poll;

use nsh_core::element::{Lifecycle, lifecycle};
use nsh_core::prelude::*;

use crate::client::query_client;

#[derive(Clone, Copy, Default, PartialEq)]
struct Connectivity {
    offline: bool,
}

/// Reports app foreground state for focus-based refetching.
#[derive(Clone, Copy, Debug, Default)]
pub struct FocusManager;

/// Returns the global [`FocusManager`] handle.
pub fn focus_manager() -> FocusManager {
    FocusManager
}

impl FocusManager {
    /// Returns `true` when the app lifecycle is not `Lifecycle::Background`.
    pub fn is_focused(&self) -> bool {
        lifecycle() != Lifecycle::Background
    }
}

/// Tracks and updates global online connectivity state.
#[derive(Clone, Copy, Debug, Default)]
pub struct OnlineManager;

/// Returns the global [`OnlineManager`] handle.
pub fn online_manager() -> OnlineManager {
    OnlineManager
}

impl OnlineManager {
    /// Returns `true` when the client is currently online.
    pub fn is_online(&self) -> bool {
        !global::<Connectivity>().get().offline
    }

    /// Sets online state and wakes paused waiters when transitioning online.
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
