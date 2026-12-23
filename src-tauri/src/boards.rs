//! The packets that light motherboards of ASUS, MSI and ASRock. Gigabyte's are in protocol.rs.
//! Every one changes what shows now; none of them saves anything to the board.

/// MSI Mystic Light, one steady color for a zone: static, full brightness, that color twice.
fn mystic_zone([r, g, b]: [u8; 3]) -> [u8; 10] {
    [1, r, g, b, 0x29, r, g, b, 0x80, 0]
}
/// Puts colors into the settings read from an MSI board, 162 or 185 bytes long. A zone is its offset
/// in there. Everything else stays as the board had it.
pub fn mystic_paint(p: &mut [u8], zones: &[(u8, [u8; 3])], board_lights: bool) {
    let new = p.len() == 185;
    let shared = if new { 74 } else { 41 };
    for &(at, color) in zones {
        let at = at as usize;
        let mut put = |at: usize| p[at..at + 10].copy_from_slice(&mystic_zone(color));
        put(at);
        if at == shared {
            // The board's own lights, one by one. 134 is a strip header on newer boards.
            for led in (at + 10..=at + if new { 90 } else { 100 }).step_by(10) {
                if !new || led != 134 {
                    put(led);
                }
            }
        } else if new && !board_lights && matches!(at, 1 | 11 | 21 | 134 | 174) {
            put(shared);
        }
        if at == 53 {
            p[at + 9] = 4;
        }
        if new && p[shared + 8] == 0x80 {
            p[shared + 8] = 0x81;
        }
    }
    p[p.len() - 1] = 0;
}
/// Hands the zones of a newer MSI board to the app: 18 rows of 16 bytes after the report number. The
/// first four are the addressable headers and the fan header, the last one stands for all.
pub fn mystic761_setup(zones: &[u8]) -> Vec<u8> {
    let mut p = vec![0; 290];
    p[0] = 0x50;
    for (i, row) in p[1..289].as_chunks_mut::<16>().0.iter_mut().enumerate() {
        let used = i < 4 || i == 17 || zones.contains(&(i as u8));
        if used {
            row.copy_from_slice(&[
                9, 255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255, 3, 0x95, 0x1E,
            ]);
        }
        if i < 4 || i == 6 && used {
            row[14] = 0x15;
        }
        row[15] = if i < 4 { 0x78 } else { 0x1E };
    }
    p
}
/// One color on every LED of a zone of a newer MSI board.
pub fn mystic761_zone(zone: u8, leds: u8, color: [u8; 3]) -> Vec<u8> {
    let (kind, port) = match zone {
        3 => (8, 0),
        4 => (6, 0),
        6 => (3, 2),
        9 => (2, 0),
        header => (4, header),
    };
    let mut p = vec![0x51, 9, kind, port, 0, 0, leds];
    p.extend(color.repeat(leds as usize));
    p.resize(727, 0);
    p
}
fn report(bytes: &[u8]) -> [u8; 65] {
    let mut p = [0; 65];
    p[..bytes.len()].copy_from_slice(bytes);
    p
}
/// Any ASUS Aura command.
pub fn aura(bytes: &[u8]) -> [u8; 65] {
    report(&[&[0xEC], bytes].concat())
}
/// Colors for the first LEDs of an ASUS channel, at most 255: 0 and up are the addressable headers,
/// 4 the board's own lights.
pub fn aura_direct(channel: u8, colors: &[[u8; 3]]) -> Vec<[u8; 65]> {
    let last = colors.len().saturating_sub(1) / 20;
    let packet = |(i, part): (usize, &[[u8; 3]])| {
        let channel = channel | if i == last { 0x80 } else { 0 };
        let head = [0x40, channel, i as u8 * 20, part.len() as u8];
        aura(&[&head[..], part.as_flattened()].concat())
    };
    colors.chunks(20).enumerate().map(packet).collect()
}
/// The zones of an ASUS board as (zone, effect channel): zone 0 is the board's own lights, 1 and up
/// the addressable headers. `said` is what the chip answered when asked for its channels.
pub fn aura_channels(table: &[u8; 60], version: &[u8], said: &[(u8, u8)]) -> Vec<(u8, u8)> {
    let (headers, lights) = (table[2], table[0x1B] > 0);
    let channel = |kind| said.iter().find(|(_, k)| *k == kind).map(|(c, _)| *c);
    let fixed = said.iter().find(|(_, k)| k & 0xF0 == 0x10).map(|(c, _)| *c);
    let told = !said.is_empty()
        && (!lights || fixed.is_some())
        && (0..headers).all(|h| channel(0x20 | h).is_some());
    let headers_first = version.starts_with(b"AULA3-AR32");
    let mut zones = vec![];
    if lights {
        zones.push((
            0,
            match fixed {
                Some(c) if told => c,
                _ if headers_first => headers,
                _ => 0,
            },
        ));
    }
    let offset = (lights && !headers_first) as u8;
    zones.extend((0..headers).map(|h| {
        let c = channel(0x20 | h).filter(|_| told);
        (h + 1, c.unwrap_or(h + offset))
    }));
    zones
}
/// One steady color on an ASRock zone. The board says for each which color comes first.
pub fn polychrome_zone(zone: u8, [r, g, b]: [u8; 3], red_first: bool) -> [u8; 65] {
    let (a, c) = if red_first { (r, g) } else { (g, r) };
    report(&[0, 0x10, 0, zone, 1, a, c, b, 0, 0xFF])
}
/// Asks an ASRock board for one of its settings.
pub fn polychrome_read(what: u8) -> [u8; 65] {
    report(&[0, 0x14, 0, what])
}
/// The zones an ASRock board has, from its LED counts and its list of zones in use.
pub fn polychrome_zones(counts: &[u8; 8], used: u8) -> Vec<u8> {
    (0..8)
        .filter(|&z| counts[z as usize] != 0x1E && used >> z & 1 == 1)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const RED: [u8; 3] = [255, 1, 2];
    #[test]
    fn mystic_light_changes_only_its_zones() {
        // 185 bytes, with a mark on every byte the app has no business changing.
        let mut p = vec![0xEE; 185];
        mystic_paint(&mut p, &[(31, RED)], false);
        assert_eq!(p[31..41], [1, 255, 1, 2, 0x29, 255, 1, 2, 0x80, 0]);
        assert_eq!(p[41], 0xEE); // how many LEDs the header has
        assert_eq!(p[42..184], [0xEE; 142]);
        assert_eq!((p[0], p[184]), (0xEE, 0)); // 184 saves to the board
                                               // Header 3 sits in the Corsair slot and says so.
        mystic_paint(&mut p, &[(53, RED)], false);
        assert_eq!(p[62], 4);
    }
    #[test]
    fn mystic_light_board_lights_go_together() {
        let mut p = vec![0; 185];
        mystic_paint(&mut p, &[(74, RED)], true);
        assert_eq!(p[82], 0x81);
        for led in (84..174).step_by(10).filter(|l| *l != 134) {
            assert_eq!(p[led..led + 4], [1, 255, 1, 2], "{led}");
        }
        assert_eq!(p[134], 0); // a strip header on newer boards
                               // Without board lights of their own, the strip headers need the shared slot set.
        let mut p = vec![0; 185];
        mystic_paint(&mut p, &[(1, RED)], false);
        assert_eq!(p[74..78], [1, 255, 1, 2]);
        let mut p = vec![0; 162];
        mystic_paint(&mut p, &[(41, RED)], true);
        assert_eq!(p[141..145], [1, 255, 1, 2]);
        assert_eq!((p[151], p[161]), (0, 0));
    }
    #[test]
    fn new_mystic_light() {
        let p = mystic761_setup(&[3, 0, 1, 2, 9]);
        assert_eq!((p.len(), p[0], p[289]), (290, 0x50, 0));
        assert_eq!(
            p[1..17],
            [9, 255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255, 3, 0x15, 0x78]
        );
        // The strip header is used, the board lights aren't.
        assert_eq!((p[9 * 16 + 1], p[9 * 16 + 15]), (9, 0x95));
        assert_eq!(
            (p[4 * 16 + 1], p[4 * 16 + 15], p[4 * 16 + 16]),
            (0, 0, 0x1E)
        );
        let p = mystic761_zone(1, 240, RED);
        assert_eq!(p[..10], [0x51, 9, 4, 1, 0, 0, 240, 255, 1, 2]);
        assert_eq!(p[7 + 239 * 3..7 + 240 * 3], RED);
        assert_eq!(mystic761_zone(3, 240, RED)[2..4], [8, 0]);
        let strip = mystic761_zone(9, 1, RED);
        assert_eq!((strip[2], strip[6], strip[10]), (2, 1, 0));
    }
    #[test]
    fn aura_splits_long_strips() {
        let p = aura_direct(2, &[RED; 45]);
        assert_eq!(p.len(), 3);
        assert_eq!(p[0][..8], [0xEC, 0x40, 2, 0, 20, 255, 1, 2]);
        assert_eq!(p[1][..5], [0xEC, 0x40, 2, 20, 20]);
        assert_eq!(p[2][..5], [0xEC, 0x40, 0x82, 40, 5]); // the last one shows them
        assert_eq!(p[2][20..], [0; 45]);
    }
    #[test]
    fn aura_reads_what_the_board_has() {
        let mut table = [0u8; 60];
        (table[2], table[0x1B], table[0x1D]) = (3, 5, 1);
        // Channels in order: board lights first, then the headers.
        assert_eq!(
            aura_channels(&table, b"AULA3-6K75-0206", &[]),
            [(0, 0), (1, 1), (2, 2), (3, 3)]
        );
        // This chip counts the headers first.
        assert_eq!(
            aura_channels(&table, b"AULA3-AR32-0207", &[]),
            [(0, 3), (1, 0), (2, 1), (3, 2)]
        );
        // Newer ones describe their channels.
        let said = [(0, 0x20), (1, 0x21), (2, 0x22), (7, 0x10)];
        assert_eq!(
            aura_channels(&table, b"", &said),
            [(0, 7), (1, 0), (2, 1), (3, 2)]
        );
        table[0x1B] = 0;
        assert_eq!(aura_channels(&table, b"", &[]), [(1, 0), (2, 1), (3, 2)]);
    }
    #[test]
    fn polychrome_orders_colors_per_zone() {
        assert_eq!(
            polychrome_zone(4, RED, false)[..10],
            [0, 0x10, 0, 4, 1, 1, 255, 2, 0, 0xFF]
        );
        assert_eq!(polychrome_zone(4, RED, true)[5..8], RED);
        // 0x1E LEDs, or a cleared bit, means the zone isn't there.
        let counts = [1, 0x1E, 80, 80, 1, 1, 1, 80];
        assert_eq!(polychrome_zones(&counts, 0b0011_1111), [0, 2, 3, 4, 5]);
    }
}
