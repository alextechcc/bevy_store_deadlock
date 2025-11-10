#![allow(non_snake_case)]

mod bevy_core;
mod bevy_dioxus;
mod main_ui;

use bevy::prelude::PluginGroup;
use bevy::prelude::{Fixed, Time};
use bevy::{
    app::{ScheduleRunnerPlugin, Startup},
    ecs::world::{FromWorld, World},
    MinimalPlugins,
};
use bevy_async_ecs::AsyncWorld;

use dioxus::{
    desktop::{Config, WindowBuilder},
    prelude::desktop,
};

use crate::{bevy_core::CoreLogic, bevy_dioxus::BevyDioxusPlugin, main_ui::ItemList};

fn main() {
    let (s, r) = crossbeam_channel::bounded(1);

    std::thread::spawn(|| {
        bevy::app::App::new()
            .add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(
                std::time::Duration::from_secs_f64(1.0 / 20.0),
            )))
            .add_plugins(BevyDioxusPlugin)
            .add_plugins(CoreLogic)
            .add_systems(Startup, move |world: &mut World| {
                s.send(AsyncWorld::from_world(world)).unwrap();
            })
            .insert_resource(Time::<Fixed>::from_hz(100.0))
            .run();
    });
    use parking_lot::deadlock;
    use std::thread;
    use std::time::Duration;

    // Create a background thread which checks for deadlocks every 10s
    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(10));
        let deadlocks = deadlock::check_deadlock();
        if deadlocks.is_empty() {
            continue;
        }

        println!("{} deadlocks detected", deadlocks.len());
        for (i, threads) in deadlocks.iter().enumerate() {
            println!("Deadlock #{}", i);
            for t in threads {
                println!("Thread Id {:#?}", t.thread_id());
                println!("{:#?}", t.backtrace());
            }
        }
    });

    dioxus::LaunchBuilder::new()
        .with_context(r.recv().unwrap())
        .with_cfg(desktop!(
            Config::new().with_window(
                WindowBuilder::new()
                    .with_title("float Bevy Dioxus")
                    .with_theme(Some(dioxus::desktop::tao::window::Theme::Dark))
            ) // .with_menu(None)
        ))
        .launch(ItemList);
}
