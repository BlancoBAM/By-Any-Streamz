use leptos::*;
use byany_common::Mood;

#[component]
pub fn MoodPicker(
    selected: ReadSignal<Option<Mood>>,
    set_selected: WriteSignal<Option<Mood>>,
) -> impl IntoView {
    let mood_labels = [
        (Mood::Chill, "Chill", "😌"),
        (Mood::Hype, "Hype", "🔥"),
        (Mood::Scary, "Scary", "👻"),
        (Mood::FeelGood, "Feel-Good", "😊"),
        (Mood::Thoughtful, "Thoughtful", "🤔"),
        (Mood::Nostalgic, "Nostalgic", "📼"),
    ];
    
    view! {
        <div class="mood-picker" role="group" aria_label="Pick a mood">
            <span class="mood-label">"Mood:"</span>
            {mood_labels.iter().map(|(mood, label, emoji)| {
                let mood = *mood;
                let label = *label;
                let emoji = *emoji;
                let is_selected = move || selected.get() == Some(mood);
                view! {
                    <button
                        class=move || format!("mood-chip {}", if is_selected() { "on" } else { "" })
                        on:click=move |_| set_selected.set(Some(mood))
                        aria_pressed=move || is_selected()
                    >
                        <span class="mood-emoji">{emoji}</span>
                        <span class="mood-text">{label}</span>
                    </button>
                }
            }).collect::<Vec<_>>()}
        </div>
    }
}