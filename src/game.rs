pub fn rnd() -> f64 { js_sys::Math::random() }
fn pick(n: i32) -> i32 { (rnd() * n as f64) as i32 }

#[derive(Clone, Copy, PartialEq)]
pub enum Art { Ei, Zelle, Samen, Keim }

#[derive(Clone, Copy, PartialEq)]
pub enum Typ { Bein, Flosse, Fuehler, Geissel }

#[derive(Clone, Copy)]
pub struct Glied { pub typ: Typ, pub seg: u32, pub gelenke: u32, pub laenge: f32, pub phase: f32 }

#[derive(Clone, Copy, PartialEq)]
pub enum Panzer { Ohne, Schild, Schnecke }

#[derive(Clone)]
pub struct Wesen {
    pub art: Art,
    pub augen: u32,
    pub segmente: u32,
    pub glieder: Vec<Glied>,
    pub panzer: Panzer,
    pub stufe: u32,
    pub form: u32, // Phytoplankton: 1 Faden, 2 Stern, 3 Fraktal
    pub farben: u32,
    pub palette: usize,
    pub seed: f32,
    pub ketten: Vec<Vec<(f64, f64)>>, // Gelenkpunkte in Pixeln
    pub x: f64, pub y: f64, pub vx: f64, pub vy: f64, pub winkel: f64,
}

impl Wesen {
    pub fn neu(art: Art) -> Self {
        let i = art as u32 as f64;
        Wesen { art, augen: 0, segmente: 0, glieder: vec![], panzer: Panzer::Ohne, stufe: 0,
            form: 0, farben: 0, palette: pick(4) as usize, seed: rnd() as f32 * 100.0, ketten: vec![],
            x: 0.18 + 0.21 * i, y: 0.25 + 0.5 * rnd(), vx: 0.0, vy: 0.0, winkel: rnd() * 6.28 }
    }

    fn glied(&mut self, typ: Typ) {
        let seg = match typ { Typ::Fuehler => 0, Typ::Geissel => self.segmente,
            _ => pick(self.segmente as i32 + 1) as u32 };
        self.glieder.push(Glied { typ, seg, gelenke: 3 + pick(2) as u32,
            laenge: 0.8 + rnd() as f32 * 0.8, phase: rnd() as f32 * 6.28 });
    }

    /// Entwicklung passend zu Art und Aufbau; ein sehr guter Treffer schaltet eine Farbe frei.
    pub fn entwickle(&mut self, gut: bool) -> &'static str {
        if gut && self.farben < 3 { self.farben += 1; }
        self.stufe += 1;
        if self.art == Art::Keim {
            if self.form == 0 { self.form = 1 + pick(3) as u32; return "Der Keim teilt sich."; }
            return "Neue Zellen wachsen.";
        }
        let n = |w: &Wesen, t: Typ| w.glieder.iter().filter(|g| g.typ == t).count();
        type Regel = (&'static str, fn(&mut Wesen));
        let mut r: Vec<Regel> = vec![];
        if self.augen < 2 { r.push(("Ein Auge ist entstanden.", |w| w.augen += 1)); }
        match self.art {
            Art::Ei => {
                if n(self, Typ::Geissel) < 5 { r.push(("Neue Tentakel!", |w| w.glied(Typ::Geissel))); }
                if n(self, Typ::Flosse) < 2 { r.push(("Segellappen!", |w| w.glied(Typ::Flosse))); }
            }
            _ => {
                if self.segmente < 14 {
                    // doppelt in der Auswahl, damit Schlangenwesen häufiger werden
                    for _ in 0..2 { r.push(("Der Körper wächst.", |w| w.segmente = (w.segmente + 2).min(14))); }
                }
                if n(self, Typ::Fuehler) < 2 { r.push(("Fühler tasten umher.", |w| w.glied(Typ::Fuehler))); }
                if n(self, Typ::Geissel) < 2 { r.push(("Eine Geißel!", |w| w.glied(Typ::Geissel))); }
                if n(self, Typ::Flosse) < 3 { r.push(("Flossen wachsen.", |w| w.glied(Typ::Flosse))); }
                if self.art == Art::Zelle && n(self, Typ::Bein) < 5 {
                    r.push(("Gegliederte Beine!", |w| w.glied(Typ::Bein)));
                }
                if self.panzer == Panzer::Ohne && self.stufe > 2 {
                    r.push(if self.art == Art::Samen { ("Ein Schneckenhaus!", |w: &mut Wesen| w.panzer = Panzer::Schnecke) }
                           else { ("Ein kleiner Panzer!", |w: &mut Wesen| w.panzer = Panzer::Schild) });
                }
            }
        }
        if r.is_empty() { return "Es ist gewachsen."; }
        let (text, f) = r[pick(r.len() as i32) as usize];
        f(self);
        text
    }
}

/// Werte sind Vielfache von 1/nenner, damit Brüche exakt bleiben.
#[derive(Clone, Copy)]
pub struct Aufgabe {
    pub art: Art,
    pub start: i32,
    pub breite: i32,
    pub nenner: i32,
    pub anker: [i32; 2],
    pub ziel: i32,
}

impl Aufgabe {
    pub fn neu(art: Art) -> Self {
        let (start, breite, nenner) = match art {
            Art::Ei => (pick(30), 20, 1),      // natürliche Zahlen
            Art::Zelle => (-15 + pick(8), 20, 1), // ganze Zahlen
            Art::Samen => { let n = [3, 4, 5, 6, 8][pick(5) as usize]; (0, 3 * n, n) } // Brüche
            Art::Keim => (pick(30), 20, 10),   // Dezimalzahlen
        };
        let a = start + pick(breite / 3 + 1);
        let b = a + breite / 3 + pick(breite / 3);
        let mut ziel = a;
        while ziel == a || ziel == b { ziel = start + pick(breite + 1); }
        Aufgabe { art, start, breite, nenner, anker: [a, b], ziel }
    }

    /// Position auf dem Strahl in 0..1
    pub fn pos(&self, wert: i32) -> f64 { (wert - self.start) as f64 / self.breite as f64 }

    /// Verlust in Prozent, relativ zum Abstand der Anker, 3 % Toleranz.
    pub fn verlust(&self, tipp: f64) -> f64 {
        let abstand = self.pos(self.anker[1]) - self.pos(self.anker[0]);
        let fehler = (tipp - self.pos(self.ziel)).abs() / abstand;
        ((fehler - 0.03).max(0.0) * 100.0).min(60.0)
    }
}
