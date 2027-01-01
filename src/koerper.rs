//! Skelett aus Ringen und Linien. Ketten ziehen nach (Längenbedingung plus schwache Ruhelage).
use crate::game::{Art, Panzer, Typ, Wesen};

pub const MAX: usize = 256;
type P = (f64, f64);
type F = [f32; 4];
const PALETTEN: [[[f32; 3]; 3]; 4] = [
    [[0.1, 0.95, 1.0], [0.35, 0.55, 1.0], [1.0, 0.85, 0.4]],
    [[1.0, 0.25, 0.45], [1.0, 0.6, 0.25], [0.95, 0.9, 1.0]],
    [[0.75, 0.45, 1.0], [1.0, 0.5, 0.85], [0.3, 1.0, 0.8]],
    [[1.0, 0.8, 0.2], [1.0, 0.45, 0.15], [0.2, 0.9, 1.0]],
];
const WEISS: F = [0.82, 0.92, 1.0, 0.8];

#[derive(Default)]
pub struct Skelett { pub seg: Vec<f32>, pub rad: Vec<f32>, pub col: Vec<f32>, pub n: usize, pub weite: f32,
    kopf: P, r: f64, naechste: usize }

impl Skelett {
    fn form(&mut self, a: P, b: P, r1: f64, r2: f64, ring: bool, c: F) {
        if self.n >= MAX { return; }
        self.n += 1;
        let l = |p: P| (((p.0 - self.kopf.0) / self.r) as f32, ((p.1 - self.kopf.1) / self.r) as f32);
        let (a, b) = (l(a), l(b));
        self.seg.extend([a.0, a.1, b.0, b.1]);
        self.rad.extend([r1 as f32, r2 as f32, if ring { 1.0 } else { 0.0 }, 0.0]);
        self.col.extend(c);
        for p in [a, b] { self.weite = self.weite.max(p.0.hypot(p.1) + r1 as f32 + 0.6); }
    }
    fn ring(&mut self, p: P, radius: f64, dicke: f64, c: F) { self.form(p, p, radius, dicke, true, c); }
    fn punkt(&mut self, p: P, radius: f64, c: F) { self.form(p, p, radius, radius, false, c); }
    fn linie(&mut self, a: P, b: P, r1: f64, r2: f64, c: F) { self.form(a, b, r1, r2, false, c); }

    /// Nächste Kette des Wesens nachziehen. `ruhe` liefert die Wunschrichtung je Gelenk.
    fn kette(&mut self, w: &mut Wesen, wurzel: P, n: usize, len: f64, steif: f64, ruhe: impl Fn(usize) -> f64) -> Vec<P> {
        let nr = self.naechste;
        self.naechste += 1;
        if w.ketten.len() <= nr { w.ketten.resize(nr + 1, vec![]); }
        let len = len * self.r;
        let k = &mut w.ketten[nr];
        if k.len() != n + 1 {
            *k = (0..=n).map(|i| weiter(wurzel, ruhe(i), len * i as f64)).collect();
        }
        k[0] = wurzel;
        for i in 1..=n {
            let soll = weiter(k[i - 1], ruhe(i), len);
            let q = (k[i].0 + (soll.0 - k[i].0) * steif, k[i].1 + (soll.1 - k[i].1) * steif);
            let d = (q.0 - k[i - 1].0, q.1 - k[i - 1].1);
            let l = d.0.hypot(d.1).max(0.001);
            k[i] = (k[i - 1].0 + d.0 / l * len, k[i - 1].1 + d.1 / l * len);
        }
        k.clone()
    }
}

fn weiter(p: P, w: f64, l: f64) -> P { (p.0 + w.cos() * l, p.1 + w.sin() * l) }

/// Farbe der Rolle 1..3, solange gesperrt leuchtendes Weiß.
fn farbe(w: &Wesen, rolle: u32) -> F {
    if w.farben >= rolle {
        let c = PALETTEN[w.palette][rolle as usize - 1];
        [c[0], c[1], c[2], 1.0]
    } else { WEISS }
}

pub fn skelett(w: &mut Wesen, t: f64, kopf: P, r: f64) -> Skelett {
    let mut s = Skelett { kopf, r, ..Default::default() };
    let t = t + w.seed as f64;
    if w.art == Art::Keim {
        pflanze(w, t, &mut s);

        web_sys::console::log_1(
            &format!(
                "SKELETT | form={} stufe={} n={} seg={} rad={} col={} weite={:.3}",
                w.form,
                w.stufe,
                s.n,
                s.seg.len(),
                s.rad.len(),
                s.col.len(),
                s.weite,
            )
            .into()
        );

        return s;
    }
    let (c1, c2, c3) = (farbe(w, 1), farbe(w, 2), farbe(w, 3));
    let vorn = w.winkel;
    let hinten = vorn + std::f64::consts::PI;
    let puls = if w.art == Art::Ei { (t * 2.2).sin() * 0.1 } else { 0.0 };

    // Kopf: Ring mit leuchtendem Kern
    s.ring(kopf, 0.9 + puls, 0.11, WEISS);
    s.punkt(kopf, 0.32, c1);
    if w.farben > 0 { s.ring(kopf, 0.58, 0.05, c1); }

    // Wirbelsäule
    let n = w.segmente as usize;
    let spine = s.kette(w, kopf, n, 1.05, 0.04, |i| hinten + (t * 3.0 - i as f64 * 0.7).sin() * 0.35);
    for i in 1..=n {
        let g = 0.62 * (1.0 - 0.5 * i as f64 / (n + 1) as f64);
        s.ring(spine[i], g, 0.09, if i % 3 == 0 { c2 } else { WEISS });
        s.punkt(spine[i], g * 0.3, if i % 2 == 0 { c1 } else { WEISS });
        if i % 3 == 1 {
            for seite in [-1.6, 1.6] {
                let d = (spine[i - 1].1 - spine[i].1).atan2(spine[i - 1].0 - spine[i].0);
                s.ring(weiter(spine[i], d + seite, (g + 0.2) * r), 0.18, 0.06, c2);
            }
        }
    }

    for gi in 0..w.glieder.len() {
        let g = w.glieder[gi];
        let (basis, steif, amp, tempo) = match g.typ {
            Typ::Bein => (1.9, 0.25, 0.5, 1.5),
            Typ::Flosse => (2.2, 0.2, 0.35, 3.0),
            Typ::Fuehler => (0.6, 0.12, 0.3, 2.0),
            Typ::Geissel => (3.14, 0.05, 0.7, 2.0),
        };
        let paarig = g.typ != Typ::Geissel;
        let an = spine[(g.seg as usize).min(n)];
        for seite in [-1.0f64, 1.0] {
            if !paarig && seite > 0.0 { continue; }
            let versatz = if paarig { basis * seite } else { basis + ((gi % 5) as f64 - 2.0) * 0.3 };
            let glieder = g.gelenke as usize;
            let len = g.laenge as f64 * 1.6 / glieder as f64;
            let phase = g.phase as f64 + seite;
            let k = s.kette(w, weiter(an, vorn + versatz, 0.6 * r), glieder, len, steif, |j|
                vorn + versatz + amp * (t * tempo + phase - j as f64 * 1.1).sin()
                    + if g.typ == Typ::Bein { 0.4 * seite * j as f64 } else { 0.0 });
            for j in 0..glieder {
                let dick = |j: usize| 0.09 * (1.0 - 0.7 * j as f64 / glieder as f64);
                if g.typ == Typ::Flosse { // durchscheinendes Segel
                    s.linie(k[j], k[j + 1], 0.07 * j as f64 + 0.06, 0.07 * j as f64 + 0.13, [c3[0], c3[1], c3[2], 0.28]);
                } else {
                    s.linie(k[j], k[j + 1], dick(j), dick(j + 1), WEISS);
                }
            }
            if g.typ != Typ::Flosse { s.punkt(k[glieder], 0.12, c3); }
        }
    }

    match w.panzer {
        Panzer::Schild => { // sichelförmiger Schild vor dem Kopf
            let bogen = |i: i32| weiter(kopf, vorn + i as f64 * 0.38, 1.35 * r);
            for i in -3..3 {
                let dick = |i: i32| 0.2 - 0.05 * i.abs() as f64;
                s.linie(bogen(i), bogen(i + 1), dick(i), dick(i + 1), c2);
            }
        }
        Panzer::Schnecke => for i in 0..6 {
            let i = i as f64;
            s.ring(weiter(kopf, hinten + 0.5 + i * 0.8, (0.75 - i * 0.1) * r), 0.8 - i * 0.11, 0.07, c2);
        },
        Panzer::Ohne => {}
    }
    s
}

fn zelle(w: &Wesen, s: &mut Skelett, p: P, g: f64) {
    let wand = if w.farben >= 3 { farbe(w, 3) } else { [0.35, 0.95, 0.5, 0.85] };
    if w.farben >= 2 {
        let c = farbe(w, 2);
        s.punkt(p, g * 0.9, [c[0], c[1], c[2], 0.35]);
    }
    s.ring(p, g, 0.08, wand);
    s.punkt(p, g * 0.32, if w.farben >= 1 { farbe(w, 1) } else { wand });
}


/// Verbindet zwei Zellen mit einem feinen Stiel.
fn stiel(s: &mut Skelett, a: P, b: P, g: f64, c: F) {
    s.linie(a, b, g * 0.18, g * 0.12, c);
}


/// Eine wachsende, asymmetrisch verzweigte Pflanzenstruktur.
fn ast(
    w: &Wesen,
    s: &mut Skelett,
    t: f64,
    von: P,
    winkel: f64,
    tiefe: u32,
    g: f64,
    spreizung: f64,
) {
    if tiefe == 0 || s.n + 8 >= MAX {
        return;
    }

    let schwung = (t * 0.45 + tiefe as f64 * 1.7).sin() * 0.08;
    let a = winkel + schwung;

    // Äste werden mit der Zellgröße länger.
    let p = weiter(von, a, g * 2.5 * s.r);

    stiel(s, von, p, g, farbe(w, 2));
    zelle(w, s, p, g);

    if tiefe > 1 {
        ast(
            w, s, t, p,
            a - spreizung,
            tiefe - 1,
            g * 0.76,
            spreizung * 0.94,
        );

        ast(
            w, s, t, p,
            a + spreizung * 0.85,
            tiefe - 1,
            g * 0.72,
            spreizung * 1.04,
        );
    }
}

/// Eine einzelne, verbundene Pflanzenachse.
fn pflanzen_arm(
    w: &Wesen,
    s: &mut Skelett,
    von: P,
    winkel: f64,
    laenge: u32,
    g: f64,
    streckung: f64,
    t: f64,
) -> Vec<P> {
    let mut punkte = vec![von];
    let mut p = von;

    for j in 1..=laenge {
        if s.n + 3 >= MAX {
            break;
        }

        let schwung = (t * 0.5 + j as f64 * 0.8).sin() * 0.07;

        // Jeder Entwicklungsfortschritt verlängert die Zellabstände.
        let q = weiter(p, winkel + schwung, streckung * s.r);

        stiel(s, p, q, g, farbe(w, 2));

        let groesse = g * (1.0 - 0.12 * j as f64 / laenge.max(1) as f64);
        zelle(w, s, q, groesse);

        punkte.push(q);
        p = q;
    }

    punkte
}


fn pflanze(w: &mut Wesen, t: f64, s: &mut Skelett) {
    let kopf = s.kopf;
    let r = s.r;
    let dreh = w.winkel;

    let stufe = w.stufe.min(20) as f64;
    let stufe_ganz = stufe as u32;

    // Kontinuierliches Wachstum bei jeder Entwicklungsstufe.
    let wachstum = 1.0 + stufe * 0.045;
    let zellwachstum = 1.0 + stufe * 0.018;
    let streckung = 1.0 + stufe * 0.035;

    // Verzweigungen entwickeln sich zusätzlich schrittweise.
    let tiefe = (1 + (stufe_ganz / 4)).min(3);
    let spreizung = 0.62 + stufe * 0.012;

    let laenge = (2.0 + stufe * 0.12).min(4.0).ceil() as u32;

    match w.form {
        // 0: Einzelzelle
        0 => {
            zelle(w, s, kopf, 0.8 * zellwachstum);
        }

        // 1: Fadenkolonie
        1 => {
            let n = (stufe_ganz + 2).min(18) as usize;

            let k = s.kette(
                w,
                kopf,
                n,
                0.72 * streckung,
                0.02,
                |i| dreh + (t * 0.8 + i as f64 * 0.6).sin() * 0.5,
            );

            for i in 0..k.len() {
                if i > 0 {
                    stiel(s, k[i - 1], k[i], 0.36 * zellwachstum, farbe(w, 2));
                }

                zelle(w, s, k[i], 0.36 * zellwachstum);
            }
        }

        // 2: Sternförmige Kolonie
        2 => {
            zelle(w, s, kopf, 0.55 * zellwachstum);

            let arme = (3 + stufe_ganz).min(10);

            for i in 0..arme {
                let a = dreh + i as f64 * 6.283 / arme as f64;

                let punkte = pflanzen_arm(
                    w, s, kopf, a,
                    laenge,
                    0.30 * zellwachstum,
                    streckung,
                    t,
                );

                for (j, p) in punkte.iter().enumerate().skip(1) {
                    if j % 2 == 0 {
                        let seite = if j % 4 == 0 { 1.0 } else { -1.0 };

                        let q = weiter(*p, a + seite * 1.1, 0.55 * r * streckung);

                        stiel(s, *p, q, 0.18 * zellwachstum, farbe(w, 2));
                        zelle(w, s, q, 0.19 * zellwachstum);
                    }
                }
            }
        }

        // 3: Klassische Korallenform
        3 => {
            zelle(w, s, kopf, 0.5 * zellwachstum);

            for i in 0..3 {
                ast(
                    w,
                    s,
                    t,
                    kopf,
                    dreh + i as f64 * 2.094,
                    tiefe,
                    0.38 * wachstum,
                    spreizung,
                );
            }
        }

        // 4: Busch – dichtes, kompaktes Wachstum
        4 => {
            zelle(w, s, kopf, 0.58 * zellwachstum);

            let arme = (3 + stufe_ganz / 2).min(8);

            for i in 0..arme {
                let a = dreh + i as f64 * 6.283 / arme as f64;

                ast(
                    w,
                    s,
                    t,
                    kopf,
                    a,
                    tiefe,
                    0.34 * wachstum,
                    spreizung * 1.15,
                );
            }
        }

        // 5: Fächer – weit aufgefächerte Äste
        5 => {
            zelle(w, s, kopf, 0.55 * zellwachstum);

            let anzahl = (3 + stufe_ganz).min(11);

            for i in 0..anzahl {
                let faktor = if anzahl > 1 {
                    i as f64 / (anzahl - 1) as f64
                } else {
                    0.5
                };

                let a = dreh - 1.15 + faktor * 2.3;

                ast(
                    w,
                    s,
                    t,
                    kopf,
                    a,
                    tiefe,
                    0.32 * wachstum,
                    spreizung * 0.8,
                );
            }
        }

        // 6: Quirl – radiale Arme mit Seitenzweigen
        6 => {
            zelle(w, s, kopf, 0.55 * zellwachstum);

            let arme = (4 + stufe_ganz / 2).min(10);

            for i in 0..arme {
                let a = dreh + i as f64 * 6.283 / arme as f64;

                let punkte = pflanzen_arm(
                    w, s, kopf, a,
                    laenge,
                    0.29 * zellwachstum,
                    streckung,
                    t,
                );

                for (j, p) in punkte.iter().enumerate().skip(1) {
                    let seite = if j % 2 == 0 { 1.0 } else { -1.0 };

                    let q = weiter(
                        *p,
                        a + seite * 1.35,
                        0.65 * r * streckung,
                    );

                    stiel(s, *p, q, 0.17 * zellwachstum, farbe(w, 2));
                    zelle(w, s, q, 0.20 * zellwachstum);
                }
            }
        }

        // 7: Koralle – unregelmäßige, asymmetrische Verzweigung
        7 => {
            zelle(w, s, kopf, 0.6 * zellwachstum);

            for i in 0..3 {
                let a = dreh
                    + i as f64 * 2.094
                    + (i as f64 * 1.7).sin() * 0.3;

                ast(
                    w,
                    s,
                    t + i as f64 * 1.3,
                    kopf,
                    a,
                    (tiefe + 1).min(4),
                    0.38 * wachstum,
                    spreizung * (1.2 + i as f64 * 0.08),
                );
            }
        }

        // 8: Blatt – zentrale Achse mit seitlichen Zellen
        8 => {
            zelle(w, s, kopf, 0.5 * zellwachstum);

            let punkte = pflanzen_arm(
                w,
                s,
                kopf,
                dreh,
                (3 + stufe_ganz / 2).min(8),
                0.32 * zellwachstum,
                streckung,
                t,
            );

            for (j, p) in punkte.iter().enumerate().skip(1) {
                let breite = (0.45 + j as f64 * 0.12) * r * streckung;

                for seite in [-1.0, 1.0] {
                    let a = dreh + seite * 1.15;
                    let q = weiter(*p, a, breite);

                    stiel(s, *p, q, 0.18 * zellwachstum, farbe(w, 2));
                    zelle(w, s, q, 0.24 * zellwachstum);
                }
            }
        }

        // 9: Kettenkolonie – mehrere verbundene Zellgruppen
        9 => {
            zelle(w, s, kopf, 0.55 * zellwachstum);

            let gruppen = (3 + stufe_ganz / 2).min(8);

            for i in 0..gruppen {
                let a = dreh + i as f64 * 6.283 / gruppen as f64;

                let mitte = weiter(
                    kopf,
                    a,
                    (1.2 + stufe * 0.06) * r * streckung,
                );

                stiel(s, kopf, mitte, 0.3 * zellwachstum, farbe(w, 2));
                zelle(w, s, mitte, 0.42 * zellwachstum);

                for j in 0..3 {
                    let seite = j as f64 * 2.094;

                    let q = weiter(
                        mitte,
                        a + seite,
                        0.55 * r * streckung,
                    );

                    stiel(s, mitte, q, 0.17 * zellwachstum, farbe(w, 2));
                    zelle(w, s, q, 0.22 * zellwachstum);
                }
            }
        }

        _ => {
            zelle(w, s, kopf, 0.8 * zellwachstum);
        }
    }
}
