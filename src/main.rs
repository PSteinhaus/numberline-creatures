mod game;
mod koerper;
mod render;

use game::{Art, Aufgabe, Wesen};
use leptos::{ev, prelude::*};
use std::rc::Rc;

#[derive(Clone, Copy)]
struct Runde { idx: usize, aufgabe: Aufgabe, stamina: f64, tipp: Option<f64>, meldung: &'static str }

fn jetzt() -> f64 { window().performance().unwrap().now() / 1000.0 }

fn schleife(r: Rc<render::Renderer>, wesen: RwSignal<Vec<Wesen>>, runde: RwSignal<Option<Runde>>) {
    request_animation_frame(move || {
        let aktiv = runde.with_untracked(|x| x.map(|x| x.idx));
        wesen.update_untracked(|w| r.draw(w, aktiv, jetzt()));
        schleife(r, wesen, runde);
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
    let canvas = NodeRef::<leptos::html::Canvas>::new();
    let strahl = NodeRef::<leptos::html::Div>::new();

    Effect::new(move |_| {
        if let Some(c) = canvas.get() {
            schleife(Rc::new(render::Renderer::new(c)), wesen, runde);
        }
    });

    let antippen = move |e: ev::MouseEvent| {
        if runde.get_untracked().is_some() { return; }
        let c = canvas.get_untracked().unwrap();
        let (br, ho) = (c.client_width() as f64, c.client_height() as f64);
        wesen.with_untracked(|w| {
            for (i, x) in w.iter().enumerate() {
                let (px, py, r) = render::lage(x, br, ho);
                if (e.client_x() as f64 - px).hypot(e.client_y() as f64 - py) < r * 1.8 {
                    runde.set(Some(Runde { idx: i, aufgabe: Aufgabe::neu(x.art), stamina: 100.0,
                        tipp: None, meldung: "Wo liegt diese Zahl?" }));
                }
            }
        });
    };

    let setzen = move |e: ev::PointerEvent| {
        let (Some(mut r), Some(el)) = (runde.get_untracked(), strahl.get_untracked()) else { return };
        if r.tipp.is_some() { return; }
        let box_ = el.get_bounding_client_rect();
        let tipp = ((e.client_x() as f64 - box_.left()) / box_.width()).clamp(0.0, 1.0);
        r.tipp = Some(tipp);
        r.stamina = (r.stamina - r.aufgabe.verlust(tipp)).max(0.0);
        if r.stamina > 0.0 {
            let gut = r.aufgabe.verlust(tipp) == 0.0;
            wesen.update(|w| r.meldung = w[r.idx].entwickle(gut));
        } else {
            r.meldung = "Erschöpft! Dein Wesen ruht sich aus.";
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
                    <div class="line" node_ref=strahl on:pointerdown=setzen>
                        {a.anker.map(|v| marke("", a.pos(v), Some(zahl(&a, v)))).collect_view()}
                        {r.tipp.map(|t| marke("guess", t, None))}
                        {r.tipp.map(|_| marke("truth", a.pos(a.ziel), None))}
                    </div>
                    {(r.tipp.is_some() && r.stamina > 0.0).then(|| view! {
                        <button on:click=move |_| runde.set(Some(Runde { aufgabe: Aufgabe::neu(a.art),
                            tipp: None, meldung: "Wo liegt diese Zahl?", ..r }))>"Nächste Zahl"</button>
                    })}" "
                    <button on:click=move |_| runde.set(None)>"Zurück ins Meer"</button>
                </div>
            }
        })}
    }
}

fn main() { mount_to_body(App) }
