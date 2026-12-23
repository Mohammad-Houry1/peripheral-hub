//! The light on graphics cards. Only cards in support/graphics-cards.json are touched.
mod bus;
mod chips;
pub mod fans;
use crate::hardware::{Card, CardChip, CARDS};
pub use bus::pnp_ids;
use bus::Bus;
pub use chips::{ene, ene_lamps, text, Effect, Look, Write};
use std::{
    thread::sleep,
    time::{Duration, Instant},
};

pub struct Light {
    pub card: &'static Card,
    bus: Bus,
    lamps: Vec<u16>,
    /// Color last sent, and when.
    shown: Option<([u8; 3], Instant)>,
    /// How long sending it took.
    took: Duration,
    steady: Steady,
}
/// For a device that keeps every change: which look to give it, and when.
#[derive(Default)]
pub struct Steady {
    wanted: Option<(Look, Instant)>,
    played: Option<Look>,
    asked: Option<Instant>,
}
impl Steady {
    /// Whether to send this look now: once, after it has stayed the same for a moment.
    pub fn due(&mut self, look: Look, now: Instant) -> bool {
        // Not asked for a while: the PC slept, and the card may have reset.
        if self
            .asked
            .is_some_and(|at| now - at > Duration::from_secs(20))
        {
            self.played = None;
        }
        self.asked = Some(now);
        if self.wanted.is_none_or(|(old, _)| old != look) {
            self.wanted = Some((look, now));
        }
        let stayed = self
            .wanted
            .is_some_and(|(_, since)| now - since >= Duration::from_millis(1500));
        let due = stayed && self.played != Some(look);
        if due {
            self.played = Some(look);
        }
        due
    }
}

/// The entries that could be a card with these IDs: one address, name or chip each.
pub fn listed(device: u32, sub: u32) -> impl Iterator<Item = &'static Card> {
    CARDS
        .iter()
        .filter(move |c| (c.pci.pci(), c.subsystem.pci()) == (device, sub))
}
/// Which of a PC's cards the app shows. They all get the same look, so it's the one that can play
/// the fewest effects.
pub fn main_card(cards: impl Iterator<Item = &'static Card>) -> Option<&'static Card> {
    cards.min_by_key(|c| !c.chip.saves())
}

impl Light {
    /// The listed card in this PC, if there is one. Sends nothing to it.
    pub fn detect() -> Option<&'static Card> {
        let cards = bus::cards();
        main_card(cards.iter().flat_map(|c| listed(c.1, c.2)))
    }
    /// The listed cards in this PC whose lighting chip answers. Changes no color.
    pub fn open() -> Vec<Self> {
        let open = |(bus, device, sub)| {
            listed(device, sub).find_map(|card| {
                Some(Self {
                    card,
                    bus,
                    lamps: chips::answers(&bus, card)?,
                    shown: None,
                    took: Duration::ZERO,
                    steady: Steady::default(),
                })
            })
        };
        bus::cards().into_iter().filter_map(open).collect()
    }
    /// Shows a color, or on a card that saves its changes, the look that plays by itself. Changes go
    /// out at most 10 times a second to keep the card's bus quiet, and an unchanged color every 5
    /// seconds in case another app replaced it.
    pub fn show(&mut self, color: [u8; 3], look: Look) -> bool {
        let chip = self.card.chip;
        if chip.saves() {
            return !self.steady.due(look, Instant::now())
                || self.send(chips::play(chip, &self.lamps, look));
        }
        // MSI's newer chip goes idle for every color, so an animation or a repeat would flicker.
        let flickers = chip == CardChip::Msi2;
        // A card with many or slow writes gets fewer colors, so the other lights keep moving.
        // ponytail: one write still holds them up while it lasts, a thread would fix that
        let least = Duration::from_millis(if flickers { 1000 } else { 90 });
        let pause = least.max(self.took * 8);
        // No recent color means first use, or the PC slept and the chip may have reset.
        let last = self
            .shown
            .map(|(old, at)| (old, at.elapsed()))
            .filter(|(_, age)| *age < Duration::from_secs(20));
        if last.is_some_and(|(old, age)| {
            age < pause || old == color && (flickers || age < Duration::from_secs(5))
        }) {
            return true;
        }
        let start = Instant::now();
        self.shown = Some((color, start));
        let sent = self.send(chips::paint(chip, &self.lamps, last.is_none(), color));
        self.took = start.elapsed();
        sent
    }
    fn send(&self, list: Vec<chips::Write>) -> bool {
        list.into_iter().all(|(register, bytes)| {
            let sent = self.bus.write(self.card.address, register, &bytes);
            let rest = self.card.chip.rest(register);
            if !rest.is_zero() {
                sleep(rest);
            }
            sent.is_some()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_look_is_sent_once_after_it_settles() {
        let look = |r| Look {
            effect: Effect::Solid,
            color: [r, 0, 0],
            brightness: 0,
            speed: 0,
        };
        let start = Instant::now();
        let at = |seconds: f64| start + Duration::from_secs_f64(seconds);
        let mut s = Steady::default();
        assert!(!s.due(look(1), at(0.0)));
        // Still changing.
        assert!(!s.due(look(2), at(1.0)) && !s.due(look(2), at(2.0)));
        assert!(s.due(look(2), at(2.6)));
        assert!((3..60).all(|t| !s.due(look(2), at(t as f64))));
        // There and back again is no change.
        assert!(!s.due(look(3), at(60.0)) && !s.due(look(2), at(61.0)));
        assert!(!s.due(look(2), at(63.0)));
        // The PC slept.
        assert!(s.due(look(2), at(1000.0)));
        assert!(!s.due(look(2), at(1001.0)));
    }
    #[test]
    fn the_card_with_fewer_effects_is_shown() {
        let card = |brand| CARDS.iter().find(|c| c.brand == brand).unwrap();
        let shown = |a, b| main_card([card(a), card(b)].into_iter()).map(|c| &c.brand[..]);
        assert_eq!(shown("ASUS", "Zotac"), Some("Zotac"));
        assert_eq!(shown("ASUS", "MSI"), Some("ASUS"));
    }
    /// Asks the real card's lighting chip who it is; changes no color.
    #[test]
    #[ignore]
    fn card_answers() {
        assert!(!Light::open().is_empty());
    }
}
