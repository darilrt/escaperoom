use std::{
    marker::PhantomData,
    mem::{Discriminant, discriminant},
};

pub type TypeID = usize;
pub type RoomID = TypeID;
pub type ObjectID = TypeID;

pub trait RoomKindTrait<O: ObjectKindTrait> {
    fn room(&mut self, escape_room: &mut EscapeRoom<Self, O>) -> RoomID
    where
        Self: Sized;
}

pub trait ObjectKindTrait: PartialEq {}

pub struct Room<T: RoomKindTrait<O>, O: ObjectKindTrait> {
    pub id: RoomID,
    pub kind: T,
    pub objects: Vec<ObjectID>,
    phantom: PhantomData<O>,
}

pub struct Object<O: ObjectKindTrait> {
    pub id: ObjectID,
    pub room: RoomID,
    pub data: O,
}

pub struct EscapeRoom<T: RoomKindTrait<O>, O: ObjectKindTrait> {
    rooms: Vec<Room<T, O>>,
    objects: Vec<Object<O>>,
    empty: RoomID,
}

pub enum Target {
    Object(ObjectID),
    Room(RoomID),
}

pub struct Escapist {
    pub current_room: RoomID,
    pub target: Target,
}

impl<T: RoomKindTrait<O>, O: ObjectKindTrait> EscapeRoom<T, O> {
    pub fn new() -> Self {
        EscapeRoom {
            rooms: Vec::new(),
            objects: Vec::new(),
            empty: 0,
        }
    }

    pub fn create_room(&mut self, mut kind: T) -> RoomID {
        kind.room(self)
    }

    pub fn room(&self, room: RoomID) -> Option<&Room<T, O>> {
        self.rooms.get(room)
    }

    pub fn object(&self, object: ObjectID) -> Option<&Object<O>> {
        self.objects.get(object)
    }

    pub fn create_empty_room(&mut self, kind: T) -> RoomID {
        let id = self.rooms.len();
        let room = Room {
            id,
            kind,
            objects: Vec::new(),
            phantom: PhantomData::default(),
        };
        self.rooms.push(room);
        id
    }

    pub fn create_object(&mut self, object: O) -> ObjectID {
        let id = self.objects.len();
        self.objects.push(Object {
            id,
            room: self.empty,
            data: object,
        });
        id
    }

    pub fn add_object(&mut self, room: RoomID, object: ObjectID) {
        if let (Some(room), Some(object)) = (self.rooms.get_mut(room), self.objects.get_mut(object))
        {
            room.objects.push(object.id);
            object.room = room.id;
        }
    }

    pub fn find_objects(&self, room: RoomID, kind: Discriminant<O>) -> Vec<ObjectID> {
        self.objects
            .iter()
            .enumerate()
            .filter(|e| e.1.room == room && discriminant(&e.1.data) == kind)
            .map(|e| e.0)
            .collect()
    }
}
