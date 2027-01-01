//! Qualle (Ei) und Nautilus (Samen): beginnen als Zelle und wachsen in festen Stufen.
//! Die Stufe steht in `ausbau[0]`.
use super::*;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const QUALLE: [&str; 10] = [
    "Die Zelle beginnt zu pulsieren.", "Eine Seite flacht ab.", "Zwei winzige Fäden sprießen.",
    "Die Zelle wölbt sich zur Glocke.", "Die Fäden werden zu Tentakeln.", "Im Inneren bilden sich Organe.",
    "Mundarme entfalten sich.", "Neue Tentakel wachsen!", "Feine Kanäle leuchten auf.",
    "Die Tentakelspitzen glühen!",
];
const NAUTILUS: [&str; 10] = [
    "Eine Seite der Zellwand wird fester.", "Eine kleine Schale entsteht.", "Zwei Fühlärmchen tasten hervor.",
    "Die Schale beginnt sich einzurollen.", "Ein Auge öffnet sich.", "Kammern teilen die Schale.",
    "Die Schale bekommt Streifen.", "Viele Arme und eine Kopfkappe!", "Ein Trichter zum Schwimmen entsteht.",
    "Die Armspitzen leuchten!",
];

pub fn entwickle(w: &mut Wesen) -> &'static str {
    let stufe = w.ausbau[0] as usize;
    if stufe >= 10 { return "Es ist gewachsen."; }
    w.ausbau[0] += 1;
    if w.art == Art::Ei { QUALLE[stufe] } else { NAUTILUS[stufe] }
}

pub fn zeichne(w: &mut Wesen, t: f64, s: &mut Skelett) {
    if w.art == Art::Ei { qualle(w, t, s) } else { nautilus(w, t, s) }
}

fn alpha(c: F, a: f32) -> F { [c[0], c[1], c[2], a] }

fn qualle(w: &mut Wesen, t: f64, s: &mut Skelett) {
    let stufe = w.ausbau[0];
    let x = stufe as f64;
    let (c1, c2, c3) = (farbe(w, 1), farbe(w, 2), farbe(w, 3));
    let (kopf, r, vorn) = (s.kopf, s.r, w.winkel);
    let form = (x / 4.0).min(1.0); // 0 = runde Zelle, 1 = Glocke
    let puls = (t * 2.2).sin() * (x / 3.0).min(1.0);
    let breite = (0.9 + 0.06 * x) * (1.0 - 0.09 * puls);
    let hoehe = (0.9 + 0.02 * x) * (1.0 + 0.1 * puls);
    // u = nach vorn, v = zur Seite
    let ort = |u: f64, v: f64| weiter(weiter(kopf, vorn, u * r), vorn + FRAC_PI_2, v * r);
    // Umriss: die Rückseite des Kreises wird mit der Zeit flach
    let rand = |i: usize| {
        let a = i as f64 / 24.0 * TAU;
        let u = a.cos() * hoehe;
        ort(if u < 0.0 { u * (1.0 - 0.9 * form) } else { u }, a.sin() * breite)
    };

    let faeden = match stufe { 0..=2 => 0, 3..=4 => 2, 5..=7 => 4, _ => 7 };
    for i in 0..faeden {
        let v = (i as f64 / (faeden - 1) as f64 - 0.5) * 1.6;
        let len = 0.06 + 0.035 * (x - 2.0);
        let k = s.kette(w, ort(-0.1, v * breite), 6, len, 0.12, |j|
            vorn + PI - v * 0.2 + 0.45 * (t * 2.2 - j as f64 * 0.8 + i as f64).sin());
        for j in 0..6 {
            s.linie(k[j], k[j + 1], 0.06 - 0.007 * j as f64, 0.053 - 0.007 * j as f64, WEISS);
        }
        if stufe >= 10 { s.punkt(k[6], 0.11, c3); }
    }

    let arme = match stufe { 0..=6 => 0, 7 => 2, _ => 4 };
    for i in 0..arme {
        let v = (i as f64 + 0.5) / arme as f64 - 0.5;
        let k = s.kette(w, ort(0.1, v * 0.7), 5, 0.3, 0.1, |j|
            vorn + PI + 0.6 * (t * 1.6 - j as f64 * 1.4 + i as f64 * 2.0).sin());
        for j in 0..5 {
            let d = 0.17 - 0.025 * j as f64;
            s.linie(k[j], k[j + 1], d, d - 0.025, alpha(c2, 0.35));
        }
    }

    for i in 0..24 {
        s.linie(rand(i), rand(i + 1), 0.09, 0.09, WEISS);
    }

    if stufe >= 6 { // vier Ringorgane
        for (u, v) in [(0.25, -0.25), (0.25, 0.25), (0.55, -0.13), (0.55, 0.13)] {
            s.ring(ort(u * hoehe, v * breite), 0.14, 0.04, c2);
        }
    } else {
        s.punkt(ort(0.05 * x, 0.0), 0.32 - 0.02 * x, c1);
    }
    if stufe >= 9 { // Kanäle
        for v in [-0.75, -0.3, 0.3, 0.75] {
            s.linie(ort(hoehe * 0.75, 0.0), ort(0.0, v * breite), 0.03, 0.03, c3);
        }
    }
}

fn nautilus(w: &mut Wesen, t: f64, s: &mut Skelett) {
    let stufe = w.ausbau[0];
    let x = stufe as f64;
    let (c1, c2, c3) = (farbe(w, 1), farbe(w, 2), farbe(w, 3));
    let (kopf, r) = (s.kopf, s.r);
    // Seitenansicht: schaut nach links oder rechts, nie auf dem Kopf
    let d = if w.winkel.cos() >= 0.0 { 1.0 } else { -1.0 };
    let welt = move |a: f64| if d > 0.0 { a } else { PI - a };
    let wippen = (t * 1.4).sin() * 0.06;

    if stufe == 0 {
        s.ring(kopf, 0.9, 0.11, WEISS);
        s.punkt(kopf, 0.32, c1);
        return;
    }

    let gross = 0.9 + 0.09 * x;
    let windungen: f64 = [0.0, 0.3, 0.55, 0.7, 0.95, 1.15, 1.4, 1.65, 1.95, 2.2, 2.5][stufe.min(10) as usize];
    // u = nach vorn, v = nach unten, relativ zur Mitte der Spirale
    let zu = (x / 4.0).min(1.0);
    let ort = |u: f64, v: f64| (
        kopf.0 + d * (u - 0.3 * gross * zu) * r,
        kopf.1 + (v - 0.25 * gross * zu + wippen) * r,
    );

    // Weichkörper: erst die ganze Zelle, später nur noch in der Öffnung
    let koerper = ort(0.1 * zu * gross, 0.6 * zu * gross);
    if stufe < 5 {
        s.ring(koerper, 0.9 - 0.13 * x, 0.08, alpha(WEISS, 0.6));
    }

    // Arme wachsen vorn aus der Öffnung
    let arme = match stufe { 0..=2 => 0, 3..=4 => 2, 5..=7 => 4, _ => 8 };
    for i in 0..arme {
        let f = i as f64 / (arme - 1) as f64;
        let wurzel = ort(0.15 * gross, (0.45 + 0.4 * f) * gross);
        let k = s.kette(w, wurzel, 4, 0.04 + 0.03 * x, 0.15, |j|
            welt(-0.35 + 0.9 * f + 0.3 * (t * 2.0 + i as f64 - j as f64).sin()));
        for j in 0..4 {
            s.linie(k[j], k[j + 1], 0.09 - 0.012 * j as f64, 0.078 - 0.012 * j as f64, WEISS);
        }
        if stufe >= 10 { s.punkt(k[4], 0.1, c3); }
    }

    if stufe >= 9 { // Trichter
        s.linie(ort(0.05 * gross, 0.85 * gross), ort(0.4 * gross, 1.1 * gross), 0.17, 0.08, alpha(c2, 0.7));
    }
    s.punkt(koerper, 0.32 + 0.02 * x, alpha(c1, 0.85));
    if stufe >= 8 { // Kopfkappe
        s.linie(ort(0.0, 0.35 * gross), ort(0.55 * gross, 0.5 * gross), 0.2, 0.08, c2);
    }
    if stufe >= 5 {
        let auge = ort(0.25 * gross, 0.6 * gross);
        s.ring(auge, 0.17, 0.05, WEISS);
        s.punkt(auge, 0.08, c3);
    }

    // Schale: logarithmische Spirale, Öffnung unten vorn
    let n = (windungen * 16.0).round() as usize;
    let punkt = |i: usize, faktor: f64| {
        let zurueck = (n - i) as f64 * TAU / 16.0;
        let a = FRAC_PI_2 - zurueck;
        let rho = gross * (-0.175 * zurueck).exp() * faktor;
        ort(-rho * a.cos(), rho * a.sin())
    };
    if stufe == 1 { // nur eine verdickte Zellwand
        for i in 0..6 {
            let bogen = |i: i32| weiter(kopf, welt(PI - 0.9 + i as f64 * 0.3), 0.9 * r);
            s.linie(bogen(i), bogen(i + 1), 0.17, 0.17, WEISS);
        }
        return;
    }
    for i in 0..n {
        s.linie(punkt(i, 1.0), punkt(i + 1, 1.0), 0.1, 0.1, WEISS);
        if stufe >= 6 && i % 4 == 0 { // Kammerwände
            s.linie(punkt(i, 1.0), punkt(i.saturating_sub(1), 0.34), 0.035, 0.035, c2);
        }
        if stufe >= 7 && i % 3 == 1 && i + 14 > n {
            s.linie(punkt(i, 0.97), punkt(i.saturating_sub(1), 0.7), 0.1, 0.02, c1);
        }
    }
}