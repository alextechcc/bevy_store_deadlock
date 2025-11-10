use std::collections::HashMap;

use bevy::ecs::system::Query;
use bevy::prelude::*;
use dioxus::prelude::*;

use crate::bevy_dioxus::{use_bevy_system, use_sync_store};

#[component]
pub fn ItemList() -> Element {
    let store = use_sync_store(|| HashMap::<Entity, Name>::default());
    use closure::closure;

    use_bevy_system(
        closure!(clone mut store, |mut q: Query<(Entity, Mut<Name>)>, mut removals: RemovedComponents<Name>| {
            for (entity, mut name) in q.iter_mut() {
                if name.is_changed() || name.is_added() {
                    store.write().insert(entity, name.clone());
                } else if let Some(v) = store.peek().get(&entity) {
                    *name = v.clone();
                }
                for removed in removals.read() {
                    store.write().remove(&removed);
                }
            }
        }
    ));

    rsx! {
        table { class: "table",
            thead {
                tr {
                    th { "Name" }
                }
            }
            tbody {
                for (_entity , mut name) in store.iter() {
                    input {
                        value: "{name}",
                        oninput: move |e| {
                            name.set(e.value().into());
                        },
                    }
                }
            }
        }
    }
}
