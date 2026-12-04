use leptos::*;
use leptos_router::*;
use crate::ui::*;
use crate::ThemeState;
use crate::components::SidebarNav;
use crate::components::BottomNav;
use crate::pages::*;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <ThemeProvider>
            <Router>
                <div class="app-shell">
                    <SidebarNav />

                    <main class="app-main">
                        <Routes>
                            <Route path="/" view=Home />
                            <Route path="/movies" view=Home />
                            <Route path="/tv" view=Home />
                            <Route path="/search" view=Search />
                            <Route path="/movie/:id" view=MovieDetail />
                            <Route path="/tv/:id" view=TvDetail />
                            <Route path="/settings" view=Settings />
                            <Route path="/*any" view=NotFound />
                        </Routes>
                    </main>

                    <BottomNav />
                </div>
            </Router>
        </ThemeProvider>
    }
}

#[component]
fn NotFound() -> impl IntoView {
    view! {
        <div class="app-main">
            <div class="empty-state">
                <h3>"404 - Not Found"</h3>
                <p>"The page you're looking for doesn't exist."</p>
                <A href="/" class="btn btn-primary">"Go Home"</A>
            </div>
        </div>
    }
}
