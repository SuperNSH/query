---
title: Authenticated API with Token Refresh
summary: Refresh expired access tokens inside your fetcher helper and avoid retrying unrecoverable 401/403 errors.
---

`nsh-query` has no built-in HTTP interceptor API. Token attachment and refresh live in your own fetch helper, while `nsh-query` handles deduplication, conditional retries (`retry` / `retry_if`), and clearing cached user data on sign-out (`client.clear()`).

Replace `https://api.example.com` with your API base URL. The TSX screen expects:

- `GET /me` (with `authorization: Bearer <accessToken>`) → `{ "name": "Ada" }` (or `401` when expired)
- `POST /auth/refresh` → `{ "accessToken": "<new-token>" }`

Source files: `examples/docs-tsx/src/auth_refresh.tsx` and `examples/docs-rust/src/auth_refresh.rs`.

<!-- sample-pair: examples/docs-tsx/src/auth_refresh.tsx | examples/docs-rust/src/auth_refresh.rs -->
```tsx
import { mount, signal, Text, View } from "nsh";
import { createQuery, QueryClient, QueryClientProvider, useQueryClient } from "nsh-query";

class AuthError extends Error {
  constructor(readonly status: number) {
    super(`HTTP ${status}`);
  }
}

const API = "https://api.example.com";
const queryClient = new QueryClient();

let accessToken: string | null = "expired-token";
let sessionEpoch = 0;
let refreshInFlight: Promise<string | null> | null = null;

async function refreshToken(): Promise<string | null> {
  if (!refreshInFlight) {
    const epoch = sessionEpoch;
    refreshInFlight = fetch(`${API}/auth/refresh`, { method: "POST" })
      .then(async (res) => {
        if (!res.ok) return null;
        const body = (await res.json()) as { accessToken: string };
        if (epoch !== sessionEpoch) return null;
        accessToken = body.accessToken;
        return accessToken;
      })
      .finally(() => {
        refreshInFlight = null;
      });
  }
  return refreshInFlight;
}

async function fetchWithAuth<T>(path: string, signal: AbortSignal): Promise<T> {
  const send = () =>
    fetch(`${API}${path}`, {
      signal,
      headers: accessToken ? { authorization: `Bearer ${accessToken}` } : {},
    });

  let res = await send();
  if (res.status === 401) {
    const next = await refreshToken();
    if (!next) throw new AuthError(401);
    res = await send();
  }
  if (!res.ok) throw new AuthError(res.status);
  return res.json() as Promise<T>;
}

function AuthenticatedProfile() {
  const client = useQueryClient();
  const signedOut = signal(false);

  const profile = createQuery<{ name: string }, AuthError>(() => ({
    queryKey: ["me"],
    queryFn: ({ signal }) => fetchWithAuth<{ name: string }>("/me", signal),
    enabled: !signedOut(),
    retry: (failureCount, error) => error.status !== 401 && error.status !== 403 && failureCount < 2,
  }));

  const signOut = () => {
    sessionEpoch += 1;
    accessToken = null;
    signedOut.set(true);
    void client.cancelQueries();
    client.clear();
  };

  return (
    <View class="gap-2 p-4">
      <Text>
        {signedOut()
          ? "Signed out"
          : profile.isPending
            ? "Loading..."
            : profile.isError
              ? `Auth error: ${profile.error.message}`
              : profile.data.name}
      </Text>
      <Text role="button" testID="sign-out" onPress={signOut}>
        Sign out
      </Text>
      <Text role="button" testID="sign-in" onPress={() => signedOut.set(false)}>
        Sign in again
      </Text>
    </View>
  );
}

mount(() => (
  <QueryClientProvider client={queryClient}>
    <AuthenticatedProfile />
  </QueryClientProvider>
));
```
```rust
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use nsh_core::prelude::*;
use nsh_query::{QueryConfig, QueryFilters, QueryOptions, query_client, use_query_config};

#[derive(Clone, Debug, PartialEq)]
pub struct AuthError {
    pub status: u16,
}

async fn fetch_with_auth(
    token: Rc<RefCell<Option<String>>>,
    epoch: u64,
    session_epoch: Rc<Cell<u64>>,
) -> Result<String, AuthError> {
    if epoch != session_epoch.get() {
        return Err(AuthError { status: 401 });
    }
    if token.borrow().as_deref() == Some("expired") {
        *token.borrow_mut() = Some("fresh".to_owned());
    }
    match token.borrow().as_deref() {
        Some("fresh") => Ok("Ada".to_owned()),
        _ => Err(AuthError { status: 401 }),
    }
}

#[component]
pub fn AuthenticatedProfile() -> impl IntoElement {
    let client = query_client();
    let token = Rc::new(RefCell::new(Some("expired".to_owned())));
    let session_epoch = Rc::new(Cell::new(0_u64));
    let signed_out = signal(false);

    let config = QueryConfig::<String, AuthError>::from(
        QueryOptions::new().enabled(move || !signed_out.get()),
    )
    .retry_if(|failure_count, error: &AuthError| {
        error.status != 401 && error.status != 403 && failure_count < 2
    });

    let fetch_token = token.clone();
    let fetch_epoch = session_epoch.clone();
    let profile = use_query_config::<String, AuthError, _, _>("me", config, move |_ctx| {
        let token = fetch_token.clone();
        let epoch = fetch_epoch.get();
        let session_epoch = fetch_epoch.clone();
        async move { fetch_with_auth(token, epoch, session_epoch).await }
    });

    view()
        .gap_2()
        .p_4()
        .child(text(move || {
            if signed_out.get() {
                "Signed out".to_owned()
            } else if profile.is_pending() {
                "Loading...".to_owned()
            } else if let Some(err) = profile.error() {
                format!("Auth error: HTTP {}", err.status)
            } else {
                profile.data().unwrap_or_default()
            }
        }))
        .child(text("Sign out").on_press(move || {
            session_epoch.set(session_epoch.get() + 1);
            *token.borrow_mut() = None;
            signed_out.set(true);
            client.cancel_queries(QueryFilters::default());
            client.clear();
        }))
}
```

## What to notice

- **Single-flight refresh (TSX)**: `refreshInFlight` deduplicates concurrent 401 refreshes so multiple mounted queries trigger only one `/auth/refresh` call.
- **Skip retrying auth failures**: `retry` (TSX) and `retry_if` (Rust) return `false` for `401` and `403` so unrecoverable auth errors fail immediately instead of burning retries.
- **Clear cache on sign-out**: cancel in-flight queries (`await client.cancelQueries()` / `client.cancel_queries(QueryFilters::default())`) **before** calling `client.clear()`, and remove any persisted cache entry from NSH `Storage` if you use persistence so the next user never sees stale data.
- **Prevent stale refresh after sign-out**: track a monotonically increasing `sessionEpoch` counter. Capture `const epoch = sessionEpoch` before starting `/auth/refresh`, increment `sessionEpoch` on sign-out, and only write `accessToken` when `epoch === sessionEpoch` so an in-flight refresh cannot restore a token after the user signs out.
- **Limit**: this example stores the token in memory for clarity. In production, store refresh tokens using your platform's secure storage and handle `refreshInFlight` deduplication in Rust the same way if multiple async requests can expire concurrently.

## Next steps

- [Retries and backoff](/query/latest/docs/guides/retries-and-backoff/)
- [Query functions, errors, and cancellation](/query/latest/docs/guides/query-functions/)
