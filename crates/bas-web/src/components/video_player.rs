#[cfg(target_arch = "wasm32")]
mod wasm_video_player {
    use leptos::*;
    use leptos::html::Video;
    use leptos_router::*;
    use crate::ui::*;
    #[cfg(target_arch = "wasm32")]
    use crate::wasm_hls::{is_supported, new, load_source, attach_media, on_event, destroy};
    
    #[cfg(not(target_arch = "wasm32"))]
    use crate::hls_stub::{is_supported, new, load_source, attach_media, on_event, destroy};
    use web_sys::{HtmlVideoElement, Event, KeyboardEvent, Element};
    use js_sys::Function;
    use wasm_bindgen::JsCast;

    #[component]
    pub fn VideoPlayer(
        #[prop(into)] src: Signal<String>,
        #[prop(optional)] poster: Option<String>,
        #[prop(optional)] on_close: Option<Callback<()>>,
    ) -> impl IntoView {
        let video_ref = create_node_ref::<Video>();
        let hls_ref = create_rw_signal::<Option<js_sys::Object>>(None);
        let (playing, set_playing) = create_signal(false);
        let (muted, set_muted) = create_signal(false);
        let (current_time, set_current_time) = create_signal(0.0);
        let (duration, set_duration) = create_signal(0.0);
        let (volume, set_volume) = create_signal(1.0);
        let (fullscreen, set_fullscreen) = create_signal(false);
        let (show_controls, set_show_controls) = create_signal(true);
        let (playback_rate, set_playback_rate) = create_signal(1.0);
        let (show_settings, set_show_settings) = create_signal(false);
        let (quality, set_quality) = create_signal("auto".to_string());
        let (subtitles, set_subtitles) = create_signal::<Vec<(String, String)>>(Vec::new());
        let (selected_subtitle, set_selected_subtitle) = create_signal(Option::<String>::None);
        let (audio_tracks, set_audio_tracks) = create_signal::<Vec<(String, String)>>(Vec::new());
        let (selected_audio, set_selected_audio) = create_signal(Option::<String>::None);
        let controls_timeout = create_rw_signal::<Option<i32>>(None);

        let format_time = move |t: f64| -> String {
            let total = t as u32;
            let hours = total / 3600;
            let minutes = (total % 3600) / 60;
            let seconds = total % 60;
            if hours > 0 {
                format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
            } else {
                format!("{:02}:{:02}", minutes, seconds)
            }
        };

        let init_hls = move |video: &HtmlVideoElement, url: &str| {
            if !is_supported() {
                video.set_src(url);
                return;
            }
            
            if let Some(hls) = hls_ref.get_untracked() {
                destroy(&hls);
            }
            
            if let Some(hls_instance) = new() {
                load_source(&hls_instance, url);
                attach_media(&hls_instance, video);
                
                let on_error = Function::new_with_args("event", "console.error('HLS error:', event)");
                on_event(&hls_instance, "error", &on_error);
                
                let on_level_switched = Function::new_with_args("event", "console.log('Quality changed:', event)");
                on_event(&hls_instance, "levelSwitched", &on_level_switched);
                
                hls_ref.set(Some(hls_instance));
            }
        };

        let play_pause = move |_| {
            if let Some(video) = video_ref.get().map(|v| (*v).clone().unchecked_into::<HtmlVideoElement>()) {
                if playing.get() {
                    video.pause().ok();
                    set_playing.set(false);
                } else {
                    let _ = video.play();
                    set_playing.set(true);
                }
            }
        };

        let toggle_mute = move |_| {
            if let Some(video) = video_ref.get().map(|v| (*v).clone().unchecked_into::<HtmlVideoElement>()) {
                video.set_muted(!muted.get());
                set_muted.set(!muted.get());
            }
        };

        let seek = move |ev: web_sys::MouseEvent| {
            if let Some(video) = video_ref.get().map(|v| (*v).clone().unchecked_into::<HtmlVideoElement>()) {
                if let Some(input) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) {
                    let time = input.value().parse::<f64>().unwrap_or(0.0);
                    video.set_current_time(time);
                    set_current_time.set(time);
                }
            }
        };

        let change_volume = move |ev: Event| {
            if let Some(video) = video_ref.get().map(|v| (*v).clone().unchecked_into::<HtmlVideoElement>()) {
                if let Some(input) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) {
                    let vol = input.value().parse::<f64>().unwrap_or(1.0);
                    video.set_volume(vol);
                    set_volume.set(vol);
                    set_muted.set(vol == 0.0);
                }
            }
        };

        let toggle_fullscreen = move |_| {
            if let Some(video) = video_ref.get().map(|v| (*v).clone().unchecked_into::<web_sys::HtmlVideoElement>()) {
                if fullscreen.get() {
                    set_fullscreen.set(false);
                } else {
                    let _ = video.request_fullscreen();
                    set_fullscreen.set(true);
                }
            }
        };

        let change_rate = move |rate: f64| {
            if let Some(video) = video_ref.get().map(|v| (*v).clone().unchecked_into::<HtmlVideoElement>()) {
                video.set_playback_rate(rate);
                set_playback_rate.set(rate);
                set_show_settings.set(false);
            }
        };

        let select_subtitle = move |track_id: Option<String>| {
            if let Some(_video) = video_ref.get().map(|v| (*v).clone().unchecked_into::<HtmlVideoElement>()) {
                set_selected_subtitle.set(track_id.clone());
            }
        };

        let handle_key_down = move |ev: KeyboardEvent| {
            if let Some(video) = video_ref.get().map(|v| (*v).clone().unchecked_into::<HtmlVideoElement>()) {
                match ev.key().as_str() {
                    " " | "k" => {
                        ev.prevent_default();
                        play_pause(());
                    }
                    "ArrowLeft" => {
                        ev.prevent_default();
                        let new_time = (video.current_time() - 10.0).max(0.0);
                        video.set_current_time(new_time);
                        set_current_time.set(new_time);
                    }
                    "ArrowRight" => {
                        ev.prevent_default();
                        let new_time = (video.current_time() + 10.0).min(video.duration());
                        video.set_current_time(new_time);
                        set_current_time.set(new_time);
                    }
                    "ArrowUp" => {
                        ev.prevent_default();
                        let new_vol = (video.volume() + 0.1).min(1.0);
                        video.set_volume(new_vol);
                        set_volume.set(new_vol);
                        set_muted.set(new_vol == 0.0);
                    }
                    "ArrowDown" => {
                        ev.prevent_default();
                        let new_vol = (video.volume() - 0.1).max(0.0);
                        video.set_volume(new_vol);
                        set_volume.set(new_vol);
                        set_muted.set(new_vol == 0.0);
                    }
                    "m" => {
                        ev.prevent_default();
                        toggle_mute(());
                    }
                    "f" => {
                        ev.prevent_default();
                        toggle_fullscreen(());
                    }
                    _ => {}
                }
            }
        };

        let on_loaded_metadata = move |_| {
            if let Some(video) = video_ref.get().map(|v| (*v).clone().unchecked_into::<HtmlVideoElement>()) {
                set_duration.set(video.duration());
            }
        };

        let on_time_update = move |_| {
            if let Some(video) = video_ref.get().map(|v| (*v).clone().unchecked_into::<HtmlVideoElement>()) {
                set_current_time.set(video.current_time());
            }
        };

        let on_ended = move |_| {
            set_playing.set(false);
            if let Some(cb) = &on_close {
                cb.call(());
            }
        };

        let on_waiting = move |_| {
            set_playing.set(false);
        };

        let on_can_play = move |_| {
            set_playing.set(true);
        };

        let handle_mouse_move = move |_| {
            set_show_controls.set(true);
            if let Some(timeout) = controls_timeout.get_untracked() {
                let _ = web_sys::window().unwrap().clear_timeout_with_handle(timeout);
            }
            let window = web_sys::window().unwrap();
            let handle = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                &Function::new_no_args(
                    "set_show_controls(false)".into(),
                ),
                3000,
            ).ok();
            controls_timeout.set(handle);
        };

        let cleanup = move || {
            if let Some(hls) = hls_ref.get_untracked() {
                destroy(&hls);
            }
        };

        on_cleanup(cleanup);

        let src_signal = src;
        create_effect(move |_| {
            if let Some(video) = video_ref.get().map(|v| (*v).clone().unchecked_into::<HtmlVideoElement>()) {
                init_hls(&video, &src_signal.get());
            }
        });

        view! {
            <div class="video-player" on:mousemove=handle_mouse_move on:mouseleave=move |_| set_show_controls.set(false) on:keydown=handle_key_down tabindex="0">
                <video
                    node_ref=video_ref
                    class="video-element"
                    poster=poster.unwrap_or_default()
                    on:loadedmetadata=on_loaded_metadata
                    on:timeupdate=on_time_update
                    on:ended=on_ended
                    on:waiting=on_waiting
                    on:canplay=on_can_play
                ></video>
                
                <Show when=move || show_controls.get() || playing.get()>
                    <div class="video-controls">
                        <div class="progress-bar" on:click=move |ev| seek(ev)>
                            <div 
                                class="progress-fill" 
                                style=move || format!("width: {}%", if duration.get() > 0.0 { current_time.get() / duration.get() * 100.0 } else { 0.0 })
                            ></div>
                            <div class="progress-tooltip">
                                {move || format!("{} / {}", format_time(current_time.get()), format_time(duration.get()))}
                            </div>
                        </div>
                        
                        <div class="controls-row">
                            <button class="control-btn" on:click=move |_| play_pause(())>
                                {move || if playing.get() { "⏸" } else { "▶" }}
                            </button>
                            
                            <button class="control-btn" on:click=move |_| {
                                if let Some(video) = video_ref.get().map(|v| (*v).clone().unchecked_into::<HtmlVideoElement>()) {
                                    let new_time = (video.current_time() - 10.0).max(0.0);
                                    video.set_current_time(new_time);
                                    set_current_time.set(new_time);
                                }
                            }>
                                "⏪"
                            </button>
                            
                            <button class="control-btn" on:click=move |_| {
                                if let Some(video) = video_ref.get().map(|v| (*v).clone().unchecked_into::<HtmlVideoElement>()) {
                                    let new_time = (video.current_time() + 10.0).min(video.duration());
                                    video.set_current_time(new_time);
                                    set_current_time.set(new_time);
                                }
                            }>
                                "⏩"
                            </button>
                            
                            <span class="time-display">
                                {move || format!("{} / {}", format_time(current_time.get()), format_time(duration.get()))}
                            </span>
                            
                            <div class="spacer"></div>
                            
                            <div class="settings-group">
                                <button class="control-btn" on:click=move |_| set_show_settings.set(!show_settings.get())>
                                    "⚙"
                                </button>
                                <Show when=move || show_settings.get()>
                                    <div class="settings-panel">
                                        <div class="setting-item">
                                            <span>"Playback Speed"</span>
                                            <div class="rate-options">
                                                {vec![0.5, 0.75, 1.0, 1.25, 1.5, 2.0].into_iter().map(|r| {
                                                    let is_active = playback_rate.get() == r;
                                                    view! {
                                                        <button 
                                                            class=move || if is_active { "rate-btn active" } else { "rate-btn" }
                                                            on:click=move |_| change_rate(r)
                                                        >
                                                            {format!("{}x", r)}
                                                        </button>
                                                    }
                                                }).collect::<Vec<_>>()}
                                            </div>
                                        </div>
                                        <div class="setting-item">
                                            <span>"Quality"</span>
                                            <div class="quality-options">
                                                <button class=move || if quality.get() == "auto" { "quality-btn active" } else { "quality-btn" } on:click=move |_| set_quality.set("auto".to_string())>"Auto"</button>
                                                <button class=move || if quality.get() == "1080" { "quality-btn active" } else { "quality-btn" } on:click=move |_| set_quality.set("1080".to_string())>"1080p"</button>
                                                <button class=move || if quality.get() == "720" { "quality-btn active" } else { "quality-btn" } on:click=move |_| set_quality.set("720".to_string())>"720p"</button>
                                                <button class=move || if quality.get() == "480" { "quality-btn active" } else { "quality-btn" } on:click=move |_| set_quality.set("480".to_string())>"480p"</button>
                                            </div>
                                        </div>
                                        <Show when=move || !subtitles.get().is_empty()>
                                            <div class="setting-item">
                                                <span>"Subtitles"</span>
                                                <div class="subtitle-options">
                                                    <button class=move || if selected_subtitle.get().is_none() { "subtitle-btn active" } else { "subtitle-btn" } on:click=move |_| select_subtitle(None)>"Off"</button>
                                                    {move || {
                                                        let subtitles_list = subtitles.get();
                                                        let sel_sub = selected_subtitle.get();
                                                        subtitles_list.into_iter().map(|(id, label)| {
                                                            let is_selected = sel_sub == Some(id.clone());
                                                            view! {
                                                                <button class=move || if is_selected { "subtitle-btn active" } else { "subtitle-btn" } on:click=move |_| select_subtitle(Some(id.clone()))>{label}</button>
                                                            }
                                                        }).collect::<Vec<_>>()
                                                    }}
                                                </div>
                                            </div>
                                        </Show>
                                        <Show when=move || !audio_tracks.get().is_empty()>
                                            <div class="setting-item">
                                                <span>"Audio"</span>
                                                <div class="audio-options">
                                                    {move || {
                                                        let audio_list = audio_tracks.get();
                                                        let sel_audio = selected_audio.get();
                                                        audio_list.into_iter().map(|(id, label)| {
                                                            let is_selected = sel_audio == Some(id.clone());
                                                            view! {
                                                                <button class=move || if is_selected { "audio-btn active" } else { "audio-btn" } on:click=move |_| {
                                                                    set_selected_audio.set(Some(id.clone()));
                                                                    // In real implementation, switch audio track
                                                                }>{label}</button>
                                                            }
                                                        }).collect::<Vec<_>>()
                                                    }}
                                                </div>
                                            </div>
                                        </Show>
                                    </div>
                                </Show>
                            </div>
                            
                            <button class="control-btn" on:click=move |_| toggle_mute(())>
                                {move || if muted.get() || volume.get() == 0.0 { "🔇" } else if volume.get() < 0.5 { "🔈" } else { "🔊" }}
                            </button>
                            <input 
                                type="range" 
                                min="0" 
                                max="1" 
                                step="0.1" 
                                prop:value=volume
                                on:input=move |ev| change_volume(ev)
                                class="volume-slider"
                            />
                            
                            <button class="control-btn" on:click=move |_| toggle_fullscreen(())>
                                {move || if fullscreen.get() { "⛶" } else { "⛶" }}
                            </button>
                        </div>
                    </div>
                </Show>
                
                <Show when=move || { !playing.get() && duration.get() > 0.0 }>
                    <div class="video-overlay">
                        <div class="overlay-content">
                            <button class="btn-primary btn-large" on:click=move |_| play_pause(())>
                                "▶ Continue Watching"
                            </button>
                            <Show when=move || on_close.is_some()>
                                <button class="btn-ghost" on:click=move |_| if let Some(cb) = &on_close { cb.call(()) }>
                                    "Close"
                                </button>
                            </Show>
                        </div>
                    </div>
                </Show>
            </div>
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native_video_player {
    use leptos::*;

    #[component]
    pub fn VideoPlayer(
        #[prop(into)] src: Signal<String>,
        #[prop(optional)] poster: Option<String>,
        #[prop(optional)] on_close: Option<Callback<()>>,
    ) -> impl IntoView {
        view! {
            <div class="video-player">
                <div class="video-overlay">
                    <div class="overlay-content">
                        <p>"Video player not available in native build"</p>
                    </div>
                </div>
            </div>
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use wasm_video_player::VideoPlayer;

#[cfg(not(target_arch = "wasm32"))]
pub use native_video_player::VideoPlayer;
