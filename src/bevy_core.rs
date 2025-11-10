use bevy::prelude::*;

pub struct CoreLogic;

impl Plugin for CoreLogic {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, start)
            .add_systems(FixedUpdate, random_mutate);
    }
}

use bevy::{
    app::{Plugin, Startup},
    ecs::{
        entity::Entity,
        system::{Commands, Query},
    },
};

#[derive(Component, Clone, Debug, PartialEq)]
pub struct Item(pub i32);

fn random_mutate(mut objects: Query<(Entity, &Name)>, mut commands: Commands, mut x: Local<u32>) {
    for (entity, name) in &mut objects.iter_mut() {
        if rand::random_bool(0.001) {
            commands.entity(entity).despawn();
        }
    }
    *x = *x + 1;
    if rand::random_bool(0.1) {
        commands.spawn((Name::new(format!("{}", *x)),));
    }
}

fn start(mut commands: Commands) {
    commands.spawn((Name::new("Item1"), Item(3)));
    commands.spawn((Name::new("Item2"), Item(3)));
    commands.spawn((Name::new("Item3"), Item(3)));
    commands.spawn((Name::new("Item4"), Item(3)));

    commands.spawn((
        Name::new("Item4"),
        Item(4),
    ));
}
