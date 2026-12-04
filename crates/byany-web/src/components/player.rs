use leptos::*;
use leptos::html::Video;
#[cfg(target_arch = "wasm32")]
use crate::wasm_hls::{is_supported, new, load_source, attach_media, on_event};

#[cfg(not(target_arch = "wasm32"))]
use crate::hls_stub::{is_supported, new, load_source, attach_media, on_event};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use js_sys::Function;

#[component]
pub fn Player(
    src: String,
    on_close: Callback<()>,
) -> impl IntoView {
    let video_ref = create_node_ref::<Video>();
    let (error, set_error) = create_signal::<Option<String>>(None);
    let (playing, set_playing) = create_signal(false);
    
    // Clone src for the effect closure
    let src_for_effect = src.clone();
    // Clone src for the view
    let src_for_view = src.clone();
    
    // Initialize HLS.js for HLS streams
    create_effect(move |_| {
        if let Some(video) = video_ref.get() {
            let src_clone = src_for_effect.clone();
            let video_element = video.clone();
            
            if src_clone.contains(".m3u8") || src_clone.contains(".m3u") {
                // HLS stream
                if is_supported() {
                    let hls = new();
                    load_source(&hls, &src_clone);
                    attach_media(&hls, &video_element);
                    
                    let on_error = Closure::wrap(Box::new(move |_event: JsValue, _data: JsValue, _error: JsValue| {
                        set_error.set(Some("HLS playback error".to_string()));
                    }) as Box<dyn FnMut(JsValue, JsValue, JsValue)>);
                    
                    let error_fn = Function::from(on_error.as_ref().clone());
                    on_event(&hls, "error", &error_fn);
                    on_error.forget();
                } else if video_element.can_play_type("application/vnd.apple.mpegurl") == "probably" || 
                          video_element.can_play_type("application/vnd.apple.mpegurl") == "maybe" {
                    // Native HLS support (Safari)
                    video_element.set_src(&src_clone);
                } else {
                    set_error.set(Some("HLS not supported in this browser".to_string()));
                }
            } else {
                // Regular video file
                video_element.set_src(&src_clone);
            }
            
            // Auto-play
            let _ = video_element.play();
            set_playing.set(true);
        }
    });
    
    let handle_key_down = move |ev: web_sys::KeyboardEvent| {
        if let Some(video) = video_ref.get() {
            let video_element = video.clone();
            match ev.key().as_str() {
                " " | "k" => {
                    ev.prevent_default();
                    if video_element.paused() {
                        let _ = video_element.play();
                        set_playing.set(true);
                    } else {
                        video_element.pause();
                        set_playing.set(false);
                    }
                }
                "ArrowRight" => {
                    ev.prevent_default();
                    video_element.set_current_time(video_element.current_time() + 10.0);
                }
                "ArrowLeft" => {
                    ev.prevent_default();
                    video_element.set_current_time(video_element.current_time() - 10.0);
                }
                "f" => {
                    ev.prevent_default();
                    if let Some(doc) = video_element.owner_document() {
                        if doc.fullscreen_element().is_some() {
                            let _ = doc.exit_fullscreen();
                        } else {
                            let _ = video_element.request_fullscreen();
                        }
                    }
                }
                "m" => {
                    video_element.set_muted(!video_element.muted());
                }
                _ => {}
            }
        }
    };
    
    let on_close_clone = on_close.clone();
    let handle_close = move |_| {
        if let Some(video) = video_ref.get() {
            video.pause();
            video.set_src("");
        }
        on_close_clone.call(());
    };
    
    view! {
        <div class="player-overlay" on:keydown=handle_key_down tabindex="0">
            <div class="player-container">
                <video
                    node_ref=video_ref
                    class="player-video"
                    controls
                    autoplay
                    playsinline
                    on:play=move |_| set_playing.set(true)
                    on:pause=move |_| set_playing.set(false)
                    on:error=move |ev: leptos::ev::ErrorEvent| {
                        let err_msg = format!("Video error: {:?}", ev);
                        set_error.set(Some(err_msg));
                    }
                >
                    <source src=&src_for_view type="application/vnd.apple.mpegurl" />
                    <source src=&src_for_view type="video/mp4" />
                    "Your browser does not support the video tag."
                </video>
                
                <Show when=move || error.get().is_some()>
                    <div class="player-error">
                        {move || error.get().unwrap_or_default()}
                        <button class="btn btn-red" on:click=handle_close>"Close"</button>
                    </div>
                </Show>
                
                <div class="player-controls">
                    <button class="player-close" on:click=handle_close attr:aria-label="Close player">
                        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M18 6L6 18M6 6l12 12"></path>
                        </svg>
                    </button>
                </div>
            </div>
        </div>
    }
}