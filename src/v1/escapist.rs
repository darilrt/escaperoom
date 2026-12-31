use crate::world::{EscapeRoom, Escapist, ObjectID, RoomID, Target};
use domain::{ObjectKind, RoomKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    StartIn(RoomID),
    Check(ObjectID),
    Find(ObjectID),
    Open(ObjectID),
}

pub fn escape(
    escape_room: &mut EscapeRoom<RoomKind, ObjectKind>,
    mut escapist: Escapist,
) -> Result<Vec<Step>, ()> {
    let mut rng = rand::thread_rng();
    let mut steps = Vec::new();
    let mut inventory = Vec::new();

    steps.push(Step::StartIn(escapist.current_room));

    let max_steps = 50;
    for _ in 0..max_steps {
        let Target::Object(target_id) = escapist.target else {
            return Err(());
        };

        let Some(obj) = escape_room.object(target_id) else {
            return Err(());
        };

        steps.push(Step::Check(target_id));

        match obj.data {
            ObjectKind::Door {
                locked: true,
                require: Some(req_id),
            } => {
                if inventory.contains(&req_id) {
                    if let Some(door) = escape_room.object_mut(target_id) {
                        if let ObjectKind::Door { locked, .. } = &mut door.data {
                            *locked = false;
                        }
                    }
                    steps.push(Step::Open(target_id));
                    return Ok(steps);
                } else {
                    // No tiene la llave -> cambia el target al objeto requerido
                    escapist.target = Target::Object(req_id);
                }
            }
            ObjectKind::Door { locked: false, .. } => {
                steps.push(Step::Open(target_id));
                return Ok(steps);
            }
            ObjectKind::Key => {
                inventory.push(target_id);
                steps.push(Step::Find(target_id));

                // Por ahora vuelve a intentar con el door (si sabes cuál es)
                // o puedes elegir otro target aleatorio con `rng`
                let _ = &mut rng;
                break;
            }
            _ => return Err(()),
        }
    }

    Err(())
}
