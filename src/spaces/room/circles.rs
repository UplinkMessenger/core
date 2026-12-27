//! What a circle can read of this person's room. Agent rooms have their own shelves.
use super::{Rooms, read, shown::RoomPerson};
use crate::circles::pages::{Roll, Writer};

impl Rooms {
    pub(crate) fn place(&self, name: &str) -> Option<(u32, bool)> {
        self.all
            .iter()
            .find(|(number, room)| room.space.room == name && !self.alone.contains_key(number))
            .map(|(&number, room)| (number, room.opened))
    }

    pub(crate) fn blend_room(&self, number: u32) -> Option<&str> {
        let room = self.all.get(&number)?;
        (room.space.blend && !self.alone.contains_key(&number)).then_some(&room.space.room)
    }

    pub(crate) fn circle_places(&self) -> std::collections::BTreeMap<&str, u32> {
        let mut places = std::collections::BTreeMap::new();
        for (number, room) in &self.all {
            if !self.alone.contains_key(number) {
                places.entry(room.space.room.as_str()).or_insert(*number);
            }
        }
        places
    }

    /// Reads each message once, and afterwards only one that changed.
    pub(crate) fn circle_roll(&self, name: &str, number: Option<u32>, roll: &mut Roll) -> bool {
        let Some(number) = number else {
            if roll.number.is_none() {
                return false;
            }
            *roll = Roll::default();
            return true;
        };
        let Some(shelves) = self.shelves.as_ref() else { return false };
        let room = &self.all[&number];
        let news = &room.news;
        let whole = roll.number != Some(number) || news.whole;
        let everyone = whole || news.everyone;
        if !everyone && news.people.is_empty() && news.messages.is_empty() && !news.state {
            return false;
        }
        let books = shelves.read(name);
        let person = |id: &str| -> RoomPerson { room.person(id, books) };
        if everyone {
            roll.people = room.known(books).into_iter().map(|id| (id.clone(), person(&id))).collect();
        } else {
            for id in &news.people {
                roll.people.insert(id.clone(), person(id));
            }
        }
        roll.number = Some(number);
        roll.receiving = room.shown.as_ref().is_some_and(|it| it.receiving);
        if whole {
            roll.clear();
            for row in shelves.page(name, None, usize::MAX) {
                if let Some(message) = read(&row) {
                    roll.insert(message.id.clone(), Writer::from(message));
                }
            }
        } else {
            for id in &news.messages {
                if let Some(message) = shelves.message(name, id).and_then(|row| read(&row)) {
                    roll.insert(id.clone(), Writer::from(message));
                } else {
                    roll.remove(id);
                }
            }
        }
        true
    }
}
