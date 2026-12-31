use crate::world::{EscapeRoom, ObjectID, ObjectKindTrait, RoomID, RoomKindTrait};

#[derive(Debug, Clone, Copy)]
pub enum RoomKind {
    Bedroom,
    Kitchen,
    Bathroom,
    LivingRoom,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ObjectKind {
    Bed,
    Light {
        is_on: bool,
    },
    Door {
        locked: bool,
        require: Option<ObjectID>,
    },
    Key,
}

impl ObjectKindTrait for ObjectKind {}

impl RoomKindTrait<ObjectKind> for RoomKind {
    fn room(&mut self, escape_room: &mut EscapeRoom<Self, ObjectKind>) -> RoomID {
        let key = escape_room.create_object(ObjectKind::Key);

        let door = escape_room.create_object(ObjectKind::Door {
            locked: true,
            require: Some(key),
        });

        let room = escape_room.create_empty_room(*self);

        escape_room.add_object(room, key);
        escape_room.add_object(room, door);

        room
    }
}
