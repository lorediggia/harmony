use eframe::egui::Color32;

pub type Palette = [Color32; 12];

pub const NOTE_NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

pub const CIRCLE_OF_FIFTHS: [usize; 12] = [0, 7, 2, 9, 4, 11, 6, 1, 8, 3, 10, 5];

pub const ACCIDENTALS: [&str; 12] = ["0", "1#", "2#", "3#", "4#", "5#", "6# / 6b", "5b", "4b", "3b", "2b", "1b"];

pub const DEFAULT_PALETTE: Palette = [
    Color32::from_rgb(210, 43, 43),
    Color32::from_rgb(129, 19, 49),
    Color32::from_rgb(255, 127, 80),
    Color32::from_rgb(184, 115, 51),
    Color32::from_rgb(255, 191, 0),
    Color32::from_rgb(175, 225, 175),
    Color32::from_rgb(9, 121, 105),
    Color32::from_rgb(100, 149, 237),
    Color32::from_rgb(25, 25, 112),
    Color32::from_rgb(218, 112, 214),
    Color32::from_rgb(93, 63, 211),
    Color32::from_rgb(204, 204, 255),
];

pub const CHROMATIC: usize = 0;
pub const MAJOR: usize = 1;
pub const MINOR: usize = 6;

pub const SCALES: &[(&str, &[usize])] = &[
    ("None (Standard)", &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
    ("Major (Ionian)", &[0, 2, 4, 5, 7, 9, 11]),
    ("Dorian", &[0, 2, 3, 5, 7, 9, 10]),
    ("Phrygian", &[0, 1, 3, 5, 7, 8, 10]),
    ("Lydian", &[0, 2, 4, 6, 7, 9, 11]),
    ("Mixolydian", &[0, 2, 4, 5, 7, 9, 10]),
    ("Minor (Aeolian)", &[0, 2, 3, 5, 7, 8, 10]),
    ("Locrian", &[0, 1, 3, 5, 6, 8, 10]),
    ("Harmonic Minor", &[0, 2, 3, 5, 7, 8, 11]),
    ("Locrian Natural 6", &[0, 1, 3, 5, 6, 9, 10]),
    ("Ionian Augmented", &[0, 2, 4, 5, 8, 9, 11]),
    ("Dorian #4", &[0, 2, 3, 6, 7, 9, 10]),
    ("Phrygian Dominant", &[0, 1, 4, 5, 7, 8, 10]),
    ("Lydian #2", &[0, 3, 4, 6, 7, 9, 11]),
    ("Altered Diminished", &[0, 1, 3, 4, 6, 8, 9]),
    ("Melodic Minor", &[0, 2, 3, 5, 7, 9, 11]),
    ("Lydian b7 (Acoustic)", &[0, 2, 4, 6, 7, 9, 10]),
    ("Superlocrian (Altered)", &[0, 1, 3, 4, 6, 8, 10]),
    ("Diminished (W-H)", &[0, 2, 3, 5, 6, 8, 9, 11]),
    ("Whole Tone", &[0, 2, 4, 6, 8, 10]),
    ("Major Pentatonic", &[0, 2, 4, 7, 9]),
    ("Minor Pentatonic", &[0, 3, 5, 7, 10]),
    ("Japanese (Hirajoshi)", &[0, 2, 3, 7, 8]),
];

pub const CHORDS: &[(&str, &str, &[usize])] = &[
    ("Built in Thirds", "Triad (1-3-5)", &[0, 2, 4]),
    ("Built in Thirds", "Seventh (1-3-5-7)", &[0, 2, 4, 6]),
    ("Built in Thirds", "Ninth (1-3-5-7-9)", &[0, 2, 4, 6, 1]),
    ("Built in Thirds", "Eleventh (1-3-5-7-9-11)", &[0, 2, 4, 6, 1, 3]),
    ("Built in Thirds", "Thirteenth (1-3-5-7-9-11-13)", &[0, 2, 4, 6, 1, 3, 5]),
    ("Suspended", "Sus2 (1-2-5)", &[0, 1, 4]),
    ("Suspended", "Sus4 (1-4-5)", &[0, 3, 4]),
    ("Suspended", "7Sus2 (1-2-5-7)", &[0, 1, 4, 6]),
    ("Suspended", "7Sus4 (1-4-5-7)", &[0, 3, 4, 6]),
    ("Added", "Add9 (1-3-5-9)", &[0, 2, 4, 1]),
    ("Added", "Add11 (1-3-5-11)", &[0, 2, 4, 3]),
    ("Added", "Add13 (1-3-5-13)", &[0, 2, 4, 5]),
    ("Alternative Structures", "Power Chord (1-5)", &[0, 4]),
    ("Alternative Structures", "Quartal 3-part (1-4-7)", &[0, 3, 6]),
    ("Alternative Structures", "Quartal 4-part (1-4-7-10)", &[0, 3, 6, 2]),
    ("Alternative Structures", "Cluster (1-2-3)", &[0, 1, 2]),
];

#[derive(Clone, Copy, PartialEq)]
pub struct Theory {
    pub root: usize,
    pub scale: usize,
    pub chord: usize,
    pub degree: Option<usize>,
}

impl Theory {
    pub fn new(root: usize, scale: usize) -> Self {
        Self { root, scale, chord: 0, degree: None }
    }

    pub fn set_key(&mut self, root: usize, scale: usize) {
        *self = Self { root, scale, degree: None, ..*self };
    }

    pub fn scale_notes(&self) -> Vec<usize> {
        SCALES[self.scale].1.iter().map(|i| (self.root + i) % 12).collect()
    }

    pub fn notes(&self) -> Vec<usize> {
        let scale = self.scale_notes();
        match self.degree {
            Some(degree) => CHORDS[self.chord].2.iter().map(|step| scale[(degree + step) % scale.len()]).collect(),
            None => scale,
        }
    }
}

pub fn degree_label(degree: usize, third: usize, fifth: usize) -> (String, &'static str) {
    let numeral = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII"][degree];
    match (third, fifth) {
        (4, 7) => (numeral.into(), "M"),
        (3, 7) => (numeral.to_lowercase(), "m"),
        (3, 6) => (numeral.to_lowercase() + "°", "dim"),
        (4, 8) => (format!("{numeral}+"), "aug"),
        _ => (numeral.into(), "?"),
    }
}
