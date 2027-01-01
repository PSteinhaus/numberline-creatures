mod game;
mod koerper;
mod render;

use game::{Art, Aufgabe, Wesen};
use leptos::{ev, prelude::*};
use std::rc::Rc;
use std::cell::Cell;

#[derive(Clone, Copy)]
struct Runde { idx: usize, aufgabe: Aufgabe, stamina: f64, tipp: Option<f64>, meldung: &'static str }

fn jetzt() -> f64 { window().performance().unwrap().now() / 1000.0 }

fn schleife(
    r: Rc<render::Renderer>,
    wesen: RwSignal<Vec<Wesen>>,
    runde: RwSignal<Option<Runde>>,
    letzte_erzeugung: Rc<Cell<f64>>,
) {
    request_animation_frame(move || {
        let zeit = jetzt();
        let aktiv = runde.with_untracked(|x| x.map(|x| x.idx));

        wesen.update_untracked(|w| {
            let anzahl = w.iter().filter(|x| x.auswaehlbar).count();

            // Niemals ohne auswählbares Wesen bleiben.
            // Langsam wieder auf vier auswählbare Wesen auffüllen.
            if anzahl == 0
                || (anzahl < 4 && zeit - letzte_erzeugung.get() >= 12.0)
            {
                w.push(Wesen::neu(game::zufalls_art()));
                letzte_erzeugung.set(zeit);
            }

            r.draw(w, aktiv, zeit);
        });

        schleife(r, wesen, runde, letzte_erzeugung);
    });
}

fn zahl(a: &Aufgabe, v: i32) -> AnyView {
    match a.art {
        Art::Keim => format!("{:.1}", v as f64 / 10.0).replace('.', ",").into_any(),
        Art::Samen => {
            let (mut x, mut y) = (v.abs(), a.nenner);
            while y != 0 { (x, y) = (y, x % y); }
            let (z, n) = (v / x, a.nenner / x);
            if n == 1 { z.to_string().into_any() }
            else { view! { <math><mfrac><mn>{z}</mn><mn>{n}</mn></mfrac></math> }.into_any() }
        }
        _ => v.to_string().replace('-', "−").into_any(),
    }
}

fn marke(klasse: &'static str, pos: f64, text: Option<AnyView>) -> impl IntoView {
    view! { <div class=format!("mark {klasse}") style:left=format!("{}%", pos * 100.0)><span>{text}</span></div> }
}

#[component]
fn App() -> impl IntoView {
    let wesen = RwSignal::new([Art::Ei, Art::Zelle, Art::Samen, Art::Keim].map(Wesen::neu).to_vec());
    let runde = RwSignal::new(None::<Runde>);
    let letzte_erzeugung = Rc::new(Cell::new(jetzt()));
    let canvas = NodeRef::<leptos::html::Canvas>::new();
    let strahl = NodeRef::<leptos::html::Div>::new();

    Effect::new(move |_| {
        if let Some(c) = canvas.get() {
            schleife(
                Rc::new(render::Renderer::new(c)),
                wesen,
                runde,
                letzte_erzeugung.clone(),
            );
        }
    });

    let antippen = move |e: ev::MouseEvent| {
        if runde.get_untracked().is_some() { return; }
        let c = canvas.get_untracked().unwrap();
        let (br, ho) = (c.client_width() as f64, c.client_height() as f64);
        wesen.with_untracked(|w| {
            for (i, x) in w.iter().enumerate() {
                if !x.auswaehlbar {
                    continue;
                }
                let (px, py, r) = render::lage(x, br, ho);
                if (e.client_x() as f64 - px).hypot(e.client_y() as f64 - py) < r * 1.8 {
                    runde.set(Some(Runde { idx: i, aufgabe: Aufgabe::neu(x.art), stamina: 100.0,
                        tipp: None, meldung: "Wo liegt diese Zahl?" }));
                }
            }
        });
    };

    let zug = RwSignal::new(None::<f64>); // Markierung, solange gedrückt

    let wert = move |e: &ev::PointerEvent| strahl.get_untracked().map(|el| {
        let b = el.get_bounding_client_rect();
        ((e.client_x() as f64 - b.left()) / b.width()).clamp(0.0, 1.0)
    });

    let druecken = move |e: ev::PointerEvent| {
        if !e.is_primary() || e.button() != 0 { return; }
        let (Some(r), Some(el)) = (runde.get_untracked(), strahl.get_untracked()) else { return };
        if r.tipp.is_some() { return; }
        e.prevent_default();
        let _ = el.set_pointer_capture(e.pointer_id()); // Ziehen auch außerhalb der Linie
        zug.set(wert(&e));
    };

    let bewegen = move |e: ev::PointerEvent| {
        if e.is_primary() && zug.get_untracked().is_some() { zug.set(wert(&e)); }
    };

    let loslassen = move |e: ev::PointerEvent| {
        if !e.is_primary() || zug.get_untracked().is_none() { return; }
        let (Some(mut r), Some(tipp)) = (runde.get_untracked(), wert(&e)) else { return };
        zug.set(None);
        r.tipp = Some(tipp);
        let verlust = r.aufgabe.verlust(tipp);
        r.stamina = (r.stamina - verlust).max(0.0);

        if r.stamina <= 0.0 {
            deaktivieren(wesen, r.idx);
            r.meldung = "Erschöpft!";
        } else if verlust <= 20.0 {
            wesen.update(|w| r.meldung = w[r.idx].entwickle(verlust == 0.0));
        } else {
            r.meldung = "Knapp daneben! Dein Wesen entwickelt sich diesmal nicht.";
        }
        runde.set(Some(r));
    };

    view! {
        <canvas node_ref=canvas on:click=antippen></canvas>
        {move || runde.get().map(|r| {
            let a = r.aufgabe;
            view! {
                <div class="panel">
                    <div class="stamina" role="meter" aria-label="Ausdauer" aria-valuenow=r.stamina>
                        <div style:width=format!("{}%", r.stamina)></div>
                    </div>
                    <p aria-live="polite">{r.meldung}" "<b>{zahl(&a, a.ziel)}</b></p>
                    <div class="line" node_ref=strahl on:pointerdown=druecken on:pointermove=bewegen
                        on:pointerup=loslassen on:pointercancel=move |_| zug.set(None)>
                        {a.anker.map(|v| marke("", a.pos(v), Some(zahl(&a, v)))).collect_view()}
                        {move || zug.get().or(r.tipp).map(|t| marke("guess", t, None))}
                        {r.tipp.map(|_| marke("truth", a.pos(a.ziel), None))}
                    </div>
                    {(r.tipp.is_some() && r.stamina > 0.0).then(|| view! {
                        <button on:click=move |_| runde.set(Some(Runde { aufgabe: Aufgabe::neu(a.art),
                            tipp: None, meldung: "Wo liegt diese Zahl?", ..r }))>"Nächste Zahl"</button>
                    })}" "
                    <button on:click=move |_| {
                        deaktivieren(wesen, r.idx);
                        runde.set(None);
                    }>
                        "Zurück ins Meer"
                    </button>
                </div>
            }
        })}
    }
}

fn deaktivieren(wesen: RwSignal<Vec<Wesen>>, idx: usize) {
    wesen.update(|w| {
        if let Some(x) = w.get_mut(idx) {
            x.auswaehlbar = false;
        }

        // Gibt es noch mindestens ein auswählbares Wesen?
        if !w.iter().any(|x| x.auswaehlbar) {
            let art = game::zufalls_art();
            w.push(Wesen::neu(art));
        }
    });
}

fn main() { mount_to_body(App) }
