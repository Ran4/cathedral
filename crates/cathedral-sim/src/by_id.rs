//! A map from ids that is gone through in their order, as a `BTreeMap` is, and looked up in
//! without a search.
//!
//! A tick asks for somebody some tens of thousands of times, and somebody is added or leaves a few
//! times a day. In a `BTreeMap` of 1 500 people each question reads through four nodes, and a third
//! of a tick went to that (`features/implemented/snabbare_simulering.md`). Here the ids lie in one
//! row and what belongs to them in another, and a small table says where in the rows an id is. In
//! return somebody new in the middle moves everybody after them.
//!
//! Nothing that can be seen of it hangs on the table: the order, the text and the saved form are
//! those of the `BTreeMap`.

use std::{borrow::Borrow, fmt, marker::PhantomData, ops::Index};

use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{MapAccess, Visitor},
};

/// A text that is ordered by its bytes, and may carry the first of them as a number.
pub trait IdText {
    fn text(&self) -> &str;
    fn head(&self) -> u64;
}

impl IdText for str {
    fn text(&self) -> &str {
        self
    }
    fn head(&self) -> u64 {
        crate::ids::head(self)
    }
}

impl IdText for String {
    fn text(&self) -> &str {
        self
    }
    fn head(&self) -> u64 {
        crate::ids::head(self)
    }
}

/// No one is at this place of the table.
const FREE: u32 = u32::MAX;

#[derive(Clone)]
pub struct ById<K, V> {
    keys: Vec<K>,
    values: Vec<V>,
    /// For each id the number of its place in the rows, at the first free place from where its head
    /// points. Its length is a power of two, and at least twice that of the rows.
    places: Vec<u32>,
}

/// Whether two texts with the same head are the same. Nearly every id is no longer than its head,
/// and then its text need not be fetched.
fn is_rest_same(one: &str, other: &str) -> bool {
    one.len() == other.len() && (one.len() <= crate::ids::HEAD_BYTES || one == other)
}

/// Where in a table of `len` places to begin.
fn first_place(head: u64, len: usize) -> usize {
    // Ids differ mostly in their last characters, which the multiplication spreads to the top.
    (head.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> (64 - len.trailing_zeros())) as usize
}

impl<K: IdText, V> ById<K, V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    fn place<Q: IdText + ?Sized>(&self, id: &Q) -> Option<usize> {
        if self.keys.is_empty() {
            return None;
        }
        let head = id.head();
        let mut at = first_place(head, self.places.len());
        loop {
            let place = self.places[at];
            if place == FREE {
                return None;
            }
            let key = &self.keys[place as usize];
            if key.head() == head && is_rest_same(key.text(), id.text()) {
                return Some(place as usize);
            }
            at = (at + 1) & (self.places.len() - 1);
        }
    }

    fn note(&mut self, place: usize) {
        let mut at = first_place(self.keys[place].head(), self.places.len());
        while self.places[at] != FREE {
            at = (at + 1) & (self.places.len() - 1);
        }
        self.places[at] = place as u32;
    }

    fn note_all(&mut self) {
        let len = (self.keys.len() * 2).next_power_of_two().max(8);
        self.places.clear();
        self.places.resize(len, FREE);
        for place in 0..self.keys.len() {
            self.note(place);
        }
    }

    pub fn contains_key<Q: IdText + ?Sized>(&self, id: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.place(id).is_some()
    }

    pub fn get<Q: IdText + ?Sized>(&self, id: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        self.place(id).map(|place| &self.values[place])
    }

    pub fn get_mut<Q: IdText + ?Sized>(&mut self, id: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        self.place(id).map(|place| &mut self.values[place])
    }

    pub fn get_key_value<Q: IdText + ?Sized>(&self, id: &Q) -> Option<(&K, &V)>
    where
        K: Borrow<Q>,
    {
        self.place(id)
            .map(|place| (&self.keys[place], &self.values[place]))
    }

    pub fn insert(&mut self, id: K, value: V) -> Option<V> {
        if let Some(place) = self.place(&id) {
            return Some(std::mem::replace(&mut self.values[place], value));
        }
        let place = self.keys.partition_point(|key| key.text() < id.text());
        let last = place == self.keys.len();
        self.keys.insert(place, id);
        self.values.insert(place, value);
        if last && self.places.len() >= self.keys.len() * 2 {
            self.note(place);
        } else {
            self.note_all();
        }
        None
    }

    pub fn remove<Q: IdText + ?Sized>(&mut self, id: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        let place = self.place(id)?;
        self.keys.remove(place);
        let value = self.values.remove(place);
        self.note_all();
        Some(value)
    }

    pub fn retain(&mut self, mut keep: impl FnMut(&K, &mut V) -> bool) {
        let all = std::mem::take(&mut self.keys).into_iter();
        let all = all.zip(std::mem::take(&mut self.values));
        for (id, mut value) in all {
            if keep(&id, &mut value) {
                self.keys.push(id);
                self.values.push(value);
            }
        }
        self.note_all();
    }

    pub fn iter(&self) -> Iter<'_, K, V> {
        self.keys.iter().zip(&self.values)
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        self.keys.iter().zip(&mut self.values)
    }

    pub fn keys(&self) -> std::slice::Iter<'_, K> {
        self.keys.iter()
    }

    pub fn values(&self) -> std::slice::Iter<'_, V> {
        self.values.iter()
    }

    pub fn values_mut(&mut self) -> std::slice::IterMut<'_, V> {
        self.values.iter_mut()
    }
}

pub type Iter<'a, K, V> = std::iter::Zip<std::slice::Iter<'a, K>, std::slice::Iter<'a, V>>;
pub type IterMut<'a, K, V> = std::iter::Zip<std::slice::Iter<'a, K>, std::slice::IterMut<'a, V>>;

impl<K, V> Default for ById<K, V> {
    fn default() -> Self {
        Self {
            keys: Vec::new(),
            values: Vec::new(),
            places: Vec::new(),
        }
    }
}

impl<K: IdText, V> FromIterator<(K, V)> for ById<K, V> {
    /// Of several with the same id, the last is kept.
    fn from_iter<I: IntoIterator<Item = (K, V)>>(people: I) -> Self {
        let mut all: Vec<(K, V)> = people.into_iter().collect();
        all.sort_by(|a, b| a.0.text().cmp(b.0.text()));
        let mut map = Self::default();
        for (id, value) in all {
            if map.keys.last().is_some_and(|last| last.text() == id.text()) {
                map.values.pop();
                map.keys.pop();
            }
            map.keys.push(id);
            map.values.push(value);
        }
        map.note_all();
        map
    }
}

impl<'a, K: IdText, V> IntoIterator for &'a ById<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = Iter<'a, K, V>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, K: IdText, V> IntoIterator for &'a mut ById<K, V> {
    type Item = (&'a K, &'a mut V);
    type IntoIter = IterMut<'a, K, V>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<K, V> IntoIterator for ById<K, V> {
    type Item = (K, V);
    type IntoIter = std::iter::Zip<std::vec::IntoIter<K>, std::vec::IntoIter<V>>;
    fn into_iter(self) -> Self::IntoIter {
        self.keys.into_iter().zip(self.values)
    }
}

impl<K: IdText + Borrow<Q>, Q: IdText + ?Sized, V> Index<&Q> for ById<K, V> {
    type Output = V;
    fn index(&self, id: &Q) -> &V {
        self.get(id).expect("no entry found for key")
    }
}

impl<K: PartialEq, V: PartialEq> PartialEq for ById<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.keys == other.keys && self.values == other.values
    }
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for ById<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map()
            .entries(self.keys.iter().zip(&self.values))
            .finish()
    }
}

impl<K: Serialize, V: Serialize> Serialize for ById<K, V> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.keys.iter().zip(&self.values))
    }
}

impl<'de, K: IdText + Deserialize<'de>, V: Deserialize<'de>> Deserialize<'de> for ById<K, V> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Entries<K, V>(PhantomData<(K, V)>);
        impl<'de, K: IdText + Deserialize<'de>, V: Deserialize<'de>> Visitor<'de> for Entries<K, V> {
            type Value = ById<K, V>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a map")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut all = Vec::new();
                while let Some(entry) = map.next_entry()? {
                    all.push(entry);
                }
                Ok(all.into_iter().collect())
            }
        }
        deserializer.deserialize_map(Entries(PhantomData))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ActorId;
    use std::collections::BTreeMap;

    /// Whatever is done to it, it is what a `BTreeMap` would be: to ask, to go through, to print
    /// and to save.
    #[test]
    fn it_answers_as_a_btree_map_does() {
        let mut map = ById::new();
        let mut tree = BTreeMap::new();
        let mut dice = 7u64;
        let mut roll = |sides: u64| {
            dice = dice.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(11);
            (dice >> 33) % sides
        };
        // Short ids, ids of more than eight characters that begin alike, and the empty one.
        let name = |n: u64| match n % 3 {
            0 => format!("p{n:04}"),
            1 => format!("x000000{}", "a".repeat(n as usize % 7)),
            _ => "ö".repeat(n as usize % 9),
        };
        for step in 0..4_000 {
            let id = ActorId::from_raw(name(roll(120)));
            match roll(4) {
                0 => assert_eq!(map.remove(&id), tree.remove(&id)),
                1 => {
                    let [one, other] = [map.get_mut(&id), tree.get_mut(&id)];
                    assert_eq!(one, other);
                    if let (Some(one), Some(other)) = (one, other) {
                        *one += 1;
                        *other += 1;
                    }
                }
                _ => assert_eq!(map.insert(id.clone(), step), tree.insert(id, step)),
            }
            let id = ActorId::from_raw(name(roll(120)));
            assert_eq!(map.get(&id), tree.get(&id));
            assert_eq!(map.get(id.as_str()), tree.get(id.as_str()));
            assert_eq!(map.contains_key(&id), tree.contains_key(&id));
            assert_eq!(map.get_key_value(&id), tree.get_key_value(&id));
            assert_eq!((map.len(), map.is_empty()), (tree.len(), tree.is_empty()));
            if step % 50 == 0 {
                assert!(map.iter().eq(&tree) && map.keys().eq(tree.keys()));
                assert!(map.values().eq(tree.values()));
                assert!(map.iter_mut().eq(tree.iter_mut()));
                assert_eq!(format!("{map:?}{map:#?}"), format!("{tree:?}{tree:#?}"));
                let saved = serde_json::to_string(&map).unwrap();
                assert_eq!(saved, serde_json::to_string(&tree).unwrap());
                let loaded: ById<ActorId, i32> = serde_json::from_str(&saved).unwrap();
                assert_eq!(loaded, map);
                assert!(loaded.into_iter().eq(tree.clone()));
            }
        }
        assert!(map.len() > 20);
        map.retain(|id, n| id.as_str().len() > 4 && *n % 2 == 0);
        tree.retain(|id, n| id.as_str().len() > 4 && *n % 2 == 0);
        assert!(map.iter().eq(&tree) && !map.is_empty());
        assert!(tree.keys().all(|id| map.get(id) == tree.get(id)));
        let twice = [("b", 1), ("a", 2), ("b", 3)].map(|(id, n)| (ActorId::from_raw(id), n));
        let twice: ById<ActorId, i32> = twice.into_iter().collect();
        assert_eq!(format!("{twice:?}"), r#"{ActorId("a"): 2, ActorId("b"): 3}"#);
    }
}
