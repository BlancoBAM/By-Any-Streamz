use crate::api::{api_login, api_register};
use crate::types::{AuthRequest, LoginRequest};
use leptos::*;
use leptos_router::*;

#[component]
pub fn Auth() -> impl IntoView {
    let (is_login, set_is_login) = create_signal(true);
    let (username, set_username) = create_signal(String::new());
    let (email, set_email) = create_signal(String::new());
    let (password, set_password) = create_signal(String::new());
    let (confirm_password, set_confirm_password) = create_signal(String::new());
    let (error, set_error) = create_signal(None::<String>);
    let (loading, set_loading) = create_signal(false);
    let navigate = use_navigate();
    let navigate = std::rc::Rc::new(navigate);

    let handle_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        set_error.set(None);
        set_loading.set(true);
        let navigate = navigate.clone();

        if is_login.get() {
            let req = LoginRequest {
                username: username.get(),
                password: password.get(),
            };
            spawn_local(async move {
                match api_login(req).await {
                    Ok(resp) => {
                        if resp.success {
                            if let Some(token) = resp.token {
                                // Store token in localStorage
                                if let Some(storage) =
                                    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                                {
                                    let _ = storage.set_item("auth_token", &token);
                                }
                            }
                            navigate("/", Default::default());
                        } else {
                            set_error.set(Some(resp.message));
                        }
                    }
                    Err(e) => set_error.set(Some(e)),
                }
                set_loading.set(false);
            });
        } else {
            if password.get() != confirm_password.get() {
                set_error.set(Some("Passwords do not match".to_string()));
                set_loading.set(false);
                return;
            }
            let req = AuthRequest {
                username: username.get(),
                email: if email.get().is_empty() {
                    None
                } else {
                    Some(email.get())
                },
                password: password.get(),
            };
            let navigate = navigate.clone();
            spawn_local(async move {
                match api_register(req).await {
                    Ok(resp) => {
                        if resp.success {
                            #[allow(clippy::collapsible_if)]
                            if let Some(token) = resp.token {
                                if let Some(storage) =
                                    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                                {
                                    let _ = storage.set_item("auth_token", &token);
                                }
                            }
                        } else {
                            set_error.set(Some(resp.message));
                        }
                        navigate("/", Default::default());
                    }
                    Err(e) => set_error.set(Some(e)),
                }
                set_loading.set(false);
            });
        }
    };

    view! {
        <div class="auth-container">
            <div class="auth-card">
                <div class="auth-header">
                    <h1>{move || if is_login.get() { "Sign In" } else { "Create Account" }}</h1>
                    <p>{move || if is_login.get() { "Welcome back to By Any Streamz" } else { "Start streaming your favorites" }}</p>
                </div>

                {move || error.get().map(|e| view! {
                    <div class="alert alert-error">{e}</div>
                })}

                <form on:submit=handle_submit class="auth-form">
                    <Show when=move || !is_login.get() fallback=|| ()>
                        <div class="form-group">
                            <label for="email">"Email"</label>
                            <input
                                type="email"
                                id="email"
                                class="input"
                                placeholder="you@example.com"
                                value=email
                                on:input=move |ev| set_email.set(event_target_value(&ev))
                            />
                        </div>
                    </Show>

                    <div class="form-group">
                        <label for="username">"Username"</label>
                        <input
                            type="text"
                            id="username"
                            class="input"
                            placeholder="Choose a username"
                            value=username
                            on:input=move |ev| set_username.set(event_target_value(&ev))
                            required
                        />
                    </div>

                    <div class="form-group">
                        <label for="password">"Password"</label>
                        <input
                            type="password"
                            id="password"
                            class="input"
                            placeholder="Enter password"
                            value=password
                            on:input=move |ev| set_password.set(event_target_value(&ev))
                            required
                        />
                    </div>

                    <Show when=move || !is_login.get() fallback=|| ()>
                        <div class="form-group">
                            <label for="confirm_password">"Confirm Password"</label>
                            <input
                                type="password"
                                id="confirm_password"
                                class="input"
                                placeholder="Confirm password"
                                value=confirm_password
                                on:input=move |ev| set_confirm_password.set(event_target_value(&ev))
                                required
                            />
                        </div>
                    </Show>

                    <button type="submit" class="btn btn-primary btn-block" disabled=loading>
                        {move || if loading.get() { "Please wait..." } else if is_login.get() { "Sign In" } else { "Create Account" }}
                    </button>
                </form>

                <div class="auth-footer">
                    <p>
                        {move || if is_login.get() { "Don't have an account?" } else { "Already have an account?" }}
                        <button
                            class="btn btn-link"
                            on:click=move |_| set_is_login.set(!is_login.get())
                        >
                            {move || if is_login.get() { "Sign Up" } else { "Sign In" }}
                        </button>
                    </p>
                </div>
            </div>
        </div>
    }
}
