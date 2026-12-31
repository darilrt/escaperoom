mod v1;
mod world;

use world::EscapeRoom;

use std::mem::discriminant;

use crate::{
    v1::{
        domain::{ObjectKind, RoomKind},
        escapist::escape,
    },
    world::{Escapist, Target},
};

fn main() {
    let mut escape_room = EscapeRoom::new();
    let bedroom = escape_room.create_room(RoomKind::Bedroom);
    let door = *escape_room
        .find_objects(
            bedroom,
            discriminant(&ObjectKind::Door {
                locked: true,
                require: None,
            }),
        )
        .first()
        .unwrap();

    let run = escape(
        &mut escape_room,
        Escapist {
            current_room: bedroom,
            target: Target::Object(door),
        },
    );

    println!("{:?}", run);
}
