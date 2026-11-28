//! Indicadores de progreso circulares (`CircularProgressIndicator`).

use gpui_kit::{canvas, div, point, prelude::*, px, Bounds, Div, PathBuilder, Pixels, Rgba};

/// Trazo de circunferencia desde `inicio` (en vueltas, 0 = arriba), en el
/// sentido de las agujas, de la fracción `parte` (1 = entera).
pub fn arco((cx, cy): (f32, f32), radio: f32, inicio: f32, parte: f32, grosor: f32) -> Option<gpui_kit::Path> {
    if parte <= 0.0 {
        return None;
    }
    let mut trazo = PathBuilder::stroke(px(grosor));
    let giro = std::f32::consts::TAU * inicio;
    let punto_en = |a: f32| point(px(cx + radio * (a + giro).sin()), px(cy - radio * (a + giro).cos()));
    let pasos = (parte * 64.0).ceil().max(1.0) as usize;
    trazo.move_to(punto_en(0.0));
    for k in 1..=pasos {
        trazo.line_to(punto_en(std::f32::consts::TAU * parte * k as f32 / pasos as f32));
    }
    if parte >= 1.0 {
        trazo.close();
    }
    trazo.build().ok()
}

/// Anillo con fondo y arco de valor con los extremos redondeados
/// (`strokeCap: StrokeCap.round`). El trazo va dentro de la caja de `lado`.
pub fn circular(lado: f32, grosor: f32, valor: f32, fondo: Rgba, color: Rgba) -> Div {
    let valor = valor.clamp(0.0, 1.0);
    let radio = (lado - grosor) / 2.0;
    let dibujo = canvas(
        |_, _, _| {},
        move |limites: Bounds<Pixels>, _, window, _| {
            let centro = (f32::from(limites.center().x), f32::from(limites.center().y));
            if let Some(anillo) = arco(centro, radio, 0.0, 1.0, grosor) {
                window.paint_path(anillo, fondo);
            }
            if let Some(hecho) = arco(centro, radio, 0.0, valor, grosor) {
                window.paint_path(hecho, color);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    // Extremos redondeados: un círculo del grosor en cada punta del arco.
    let punta = move |vuelta: f32| {
        let a = std::f32::consts::TAU * vuelta;
        let (x, y) = (lado / 2.0 + radio * a.sin() - grosor / 2.0, lado / 2.0 - radio * a.cos() - grosor / 2.0);
        div().absolute().left(px(x)).top(px(y)).size(px(grosor)).rounded_full().bg(color)
    };
    let con_puntas = valor > 0.0 && valor < 1.0;
    div().relative().size(px(lado)).flex_none().child(dibujo).when(con_puntas, |d| d.child(punta(0.0)).child(punta(valor)))
}
