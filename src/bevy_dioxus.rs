use bevy::{
    app::{App, Plugin, PostUpdate},
    ecs::{
        system::{Commands, IntoSystem, ResMut, SystemId},
        world::World,
    },
    prelude::Res,
    tasks::block_on,
};
use bevy_async_ecs::{AsyncEcsPlugin, AsyncWorld};
use closure::closure;
use dioxus::dioxus_core::use_drop;
use dioxus::prelude::*;
use std::{
    collections::HashMap,
    default::Default,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};

#[derive(bevy::prelude::Resource, Default)]
pub struct UiSystems(pub HashMap<SystemId, Arc<AtomicBool>>);

pub struct BevyDioxusPlugin;

impl Plugin for BevyDioxusPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(UiSystems::default())
            .add_plugins(AsyncEcsPlugin)
            .add_systems(PostUpdate, update_ui);
    }
}

fn update_ui(mut cmds: Commands, mut systems: ResMut<UiSystems>) {
    let mut systems_to_remove = Vec::new();
    for (&system_id, alive) in systems.0.iter() {
        if alive.load(Ordering::Relaxed) {
            cmds.run_system(system_id);
        } else {
            systems_to_remove.push(system_id);
        }
    }
    for system in systems_to_remove {
        systems.0.remove(&system);
        cmds.unregister_system(system);
    }
}

pub fn use_bevy_system<S, M>(system_fn: S)
where
    S: IntoSystem<(), (), M> + Send + 'static + Sync,
{
    let system_id_slot: Arc<Mutex<Option<SystemId>>> = Arc::new(Mutex::new(None));
    let alive = Arc::new(AtomicBool::new(true));
    let world = use_context::<AsyncWorld>().clone();

    use_hook({
        let world = world.clone();
        let system_id_slot = system_id_slot.clone();
        let alive = alive.clone();

        move || {
            block_on(async move {
                let _ = world
                    .apply(move |world: &mut World| {
                        let system_id = world.register_system(system_fn);
                        *system_id_slot.lock().unwrap() = Some(system_id);

                        if let Some(mut map) = world.get_resource_mut::<UiSystems>() {
                            map.0.insert(system_id, alive.clone());
                        }
                    })
                    .await;
            });
        }
    });

    use_drop(move || {
        alive.store(false, Ordering::Relaxed);
    });
}

pub fn run_system<S, M>(system_fn: S)
where
    S: IntoSystem<(), (), M> + Send + 'static + Sync,
{
    let world = use_context::<AsyncWorld>();
    spawn(async move {
        world.run_system(system_fn).await;
    });
}

pub fn use_sync_store<T, F>(make_default: F) -> Store<T, WriteSignal<T, SyncStorage>>
where
    T: 'static + Send + Sync,
    F: FnOnce() -> T + 'static,
{
    use_hook(move || Store::new_maybe_sync(make_default())).into()
}
