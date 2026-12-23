pub const OPEN_NOTES: [usize; 6] = [4, 9, 2, 7, 11, 4];
pub const OPEN_FREQS: [f32; 6] = [82.41, 110.0, 146.83, 196.0, 246.94, 329.63];

pub type Voicing = [Option<u8>; 6];

pub fn lowest_fret(v: &Voicing) -> u8 {
    v.iter().flatten().copied().filter(|&f| f > 0).min().unwrap_or(0)
}

fn shapes(intervals: &[usize]) -> &'static [&'static str] {
    match intervals {
        [0, 4, 7] => &["022100", "x02220", "xx0232", "x32010", "320003"],
        [0, 3, 7] => &["022000", "x02210", "xx0231"],
        [0, 4, 8] => &["032110"],
        [0, 2, 7] => &["x02200", "xx0230"],
        [0, 5, 7] => &["022200", "x02230", "xx0233"],
        [0, 7] => &["022xxx", "x022xx", "xx023x"],
        [0, 4, 7, 10] => &["020100", "x02020", "xx0212", "x32310", "320001"],
        [0, 4, 7, 11] => &["021100", "x02120", "xx0222", "x32000", "320002"],
        [0, 3, 7, 10] => &["020000", "x02010", "xx0211"],
        [0, 3, 6, 10] => &["012030", "x0101x", "xx0111"],
        [0, 3, 6, 9] => &["x23131", "012020"],
        [0, 5, 7, 10] => &["020200", "x02030", "xx0213"],
        _ => &[],
    }
}

fn transpose(shape: &str, root: usize) -> Voicing {
    let mut v = [None; 6];
    for (fret, c) in v.iter_mut().zip(shape.chars()) {
        *fret = c.to_digit(10).map(|d| d as u8);
    }
    let bass = (0..6).find_map(|s| v[s].map(|f| OPEN_NOTES[s] + f as usize)).unwrap_or(root);
    let shift = (root + 24 - bass) % 12;
    v.map(|fret| fret.map(|f| f + shift as u8))
}

pub fn generate(chord: &[usize]) -> Vec<Voicing> {
    let root = chord[0];
    let mut intervals: Vec<_> = chord.iter().map(|n| (n + 12 - root) % 12).collect();
    intervals.sort();
    intervals.dedup();

    let mut known: Vec<_> = shapes(&intervals).iter().map(|s| transpose(s, root)).collect();
    if !known.is_empty() {
        known.sort_by_key(lowest_fret);
        return known;
    }

    let mut search = Search { root, notes: chord.iter().fold(0, |set, n| set | 1 << n), best: [None; 12] };
    for start in 0..=18 {
        search.run(start, 0, &mut [None; 6], 0);
    }
    search.best.into_iter().flatten().take(6).collect()
}

struct Search {
    root: usize,
    notes: u16,
    best: [Option<Voicing>; 12],
}

impl Search {
    fn run(&mut self, start: u8, string: usize, v: &mut Voicing, played: u16) {
        if string == 6 {
            let low = lowest_fret(v);
            let fingers_above = v.iter().flatten().filter(|&&f| f > low).count();
            let slot = &mut self.best[low as usize / 2];
            if played == self.notes
                && v.iter().flatten().count() >= 3
                && fingers_above <= 4
                && slot.map_or(true, |best| low < lowest_fret(&best))
            {
                *slot = Some(*v);
            }
            return;
        }

        v[string] = None;
        self.run(start, string + 1, v, played);

        if played != 0 && v[string - 1].is_none() {
            return;
        }
        for fret in std::iter::once(0).chain(start.max(1)..=start + 4) {
            let note = (OPEN_NOTES[string] + fret as usize) % 12;
            if self.notes & 1 << note != 0 && (played != 0 || note == self.root) {
                v[string] = Some(fret);
                self.run(start, string + 1, v, played | 1 << note);
            }
        }
        v[string] = None;
    }
}
