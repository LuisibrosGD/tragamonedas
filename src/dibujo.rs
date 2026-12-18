//! Todo lo que se dibuja en pantalla.
//!
//! macroquad funciona en "modo inmediato": en cada cuadro (60 por segundo)
//! se borra la pantalla y se vuelve a dibujar todo desde cero.

use macroquad::prelude::*;

use crate::maquina::{Maquina, Mensaje};
use crate::premios::{PAGO_DOS_CEREZAS, Simbolo};

pub const ANCHO: f32 = 900.0;
pub const ALTO: f32 = 640.0;

// ---------- Medidas ----------

const CELDA: f32 = 90.0; // alto de cada casilla del rodillo
const RODILLO_ANCHO: f32 = 150.0;
const RODILLO_SEPARACION: f32 = 20.0;
const RODILLOS_X: f32 = 60.0;
const VENTANA_Y: f32 = 160.0;
const VENTANA_ALTO: f32 = CELDA * 3.0; // se ven 3 casillas
const CENTRO_Y: f32 = VENTANA_Y + VENTANA_ALTO / 2.0;
const CENTRO_RODILLOS_X: f32 = RODILLOS_X + (RODILLO_ANCHO * 3.0 + RODILLO_SEPARACION * 2.0) / 2.0;

pub const BOTON_MENOS: Rect = Rect { x: 60.0, y: 530.0, w: 56.0, h: 56.0 };
pub const BOTON_MAS: Rect = Rect { x: 214.0, y: 530.0, w: 56.0, h: 56.0 };
pub const BOTON_GIRAR: Rect = Rect { x: 320.0, y: 520.0, w: 210.0, h: 70.0 };

// ---------- Colores ----------

const FONDO: Color = Color { r: 0.13, g: 0.05, b: 0.22, a: 1.0 };
const PANEL: Color = Color { r: 0.08, g: 0.02, b: 0.14, a: 1.0 };
const DORADO: Color = Color { r: 1.0, g: 0.78, b: 0.2, a: 1.0 };
const CREMA: Color = Color { r: 0.98, g: 0.96, b: 0.9, a: 1.0 };
const SOMBRA: Color = Color { r: 0.0, g: 0.0, b: 0.0, a: 0.22 };
const GRIS_TEXTO: Color = Color { r: 0.7, g: 0.65, b: 0.78, a: 1.0 };

fn rodillo_x(i: usize) -> f32 {
    RODILLOS_X + i as f32 * (RODILLO_ANCHO + RODILLO_SEPARACION)
}

// ---------- Texto ----------

fn texto(t: &str, x: f32, y: f32, tam: f32, color: Color, fuente: Option<&Font>) {
    draw_text_ex(
        t,
        x,
        y,
        TextParams { font: fuente, font_size: tam as u16, color, ..Default::default() },
    );
}

/// Dibuja texto centrado en `cx`. `y` es la línea base (la parte de abajo de las letras).
fn texto_centrado(t: &str, cx: f32, y: f32, tam: f32, color: Color, fuente: Option<&Font>) {
    let ancho = measure_text(t, fuente, tam as u16, 1.0).width;
    texto(t, cx - ancho / 2.0, y, tam, color, fuente);
}

// ---------- Pantalla completa ----------

pub fn pantalla(m: &Maquina, fuente: Option<&Font>) {
    clear_background(FONDO);

    // 1. Los rodillos con sus símbolos.
    for (i, rodillo) in m.rodillos.iter().enumerate() {
        let x = rodillo_x(i);
        draw_rectangle(x, VENTANA_Y, RODILLO_ANCHO, VENTANA_ALTO, CREMA);
        for (desplazamiento, simbolo) in rodillo.visibles() {
            let cy = CENTRO_Y + desplazamiento * CELDA;
            dibujar_simbolo(simbolo, x + RODILLO_ANCHO / 2.0, cy, 1.0, fuente);
        }
        // Sombras arriba y abajo: dan sensación de cilindro.
        draw_rectangle(x, VENTANA_Y, RODILLO_ANCHO, 35.0, SOMBRA);
        draw_rectangle(x, VENTANA_Y + VENTANA_ALTO - 35.0, RODILLO_ANCHO, 35.0, SOMBRA);
    }

    // 2. "Máscaras": tapan los símbolos que se salen de la ventana.
    //    Por eso se dibujan DESPUÉS de los rodillos y ANTES que el resto.
    let abajo = VENTANA_Y + VENTANA_ALTO;
    draw_rectangle(0.0, 0.0, ANCHO, VENTANA_Y, FONDO);
    draw_rectangle(0.0, abajo, ANCHO, ALTO - abajo, FONDO);

    // 3. Marcos y línea de pago.
    for i in 0..3 {
        draw_rectangle_lines(
            rodillo_x(i) - 4.0,
            VENTANA_Y - 4.0,
            RODILLO_ANCHO + 8.0,
            VENTANA_ALTO + 8.0,
            6.0,
            DORADO,
        );
    }
    dibujar_linea_de_pago(m);

    // 4. Título.
    texto_centrado("TRAGAMONEDAS", CENTRO_RODILLOS_X + 3.0, 88.0, 64.0, MAROON, fuente);
    texto_centrado("TRAGAMONEDAS", CENTRO_RODILLOS_X, 85.0, 64.0, DORADO, fuente);
    texto_centrado(
        "Créditos de juego · sin dinero real",
        CENTRO_RODILLOS_X,
        125.0,
        20.0,
        GRIS_TEXTO,
        fuente,
    );

    // 5. Tabla de premios, controles y mensaje.
    dibujar_tabla_de_premios(fuente);
    dibujar_controles(m, fuente);
    dibujar_mensaje(m, fuente);
}

fn ganando(m: &Maquina) -> bool {
    matches!(m.mensaje, Mensaje::Premio(_))
}

/// Parpadeo: alterna entre verdadero y falso varias veces por segundo.
fn parpadeo(m: &Maquina) -> bool {
    (m.tiempo * 8.0).sin() > 0.0
}

fn dibujar_linea_de_pago(m: &Maquina) {
    let color = if ganando(m) && parpadeo(m) {
        YELLOW
    } else {
        Color { r: 0.9, g: 0.1, b: 0.15, a: 0.75 }
    };
    let x_ini = RODILLOS_X - 22.0;
    let x_fin = rodillo_x(2) + RODILLO_ANCHO + 22.0;

    draw_line(x_ini, CENTRO_Y, x_fin, CENTRO_Y, 3.0, color);
    draw_triangle(
        vec2(x_ini - 14.0, CENTRO_Y - 12.0),
        vec2(x_ini - 14.0, CENTRO_Y + 12.0),
        vec2(x_ini + 4.0, CENTRO_Y),
        color,
    );
    draw_triangle(
        vec2(x_fin + 14.0, CENTRO_Y - 12.0),
        vec2(x_fin + 14.0, CENTRO_Y + 12.0),
        vec2(x_fin - 4.0, CENTRO_Y),
        color,
    );
}

fn dibujar_tabla_de_premios(fuente: Option<&Font>) {
    let (x, y, w, h) = (590.0, 150.0, 270.0, 450.0);
    let cx = x + w / 2.0;
    draw_rectangle(x, y, w, h, PANEL);
    draw_rectangle_lines(x, y, w, h, 3.0, DORADO);

    texto_centrado("PREMIOS", cx, y + 38.0, 32.0, DORADO, fuente);
    texto_centrado("(multiplican tu apuesta)", cx, y + 62.0, 17.0, GRIS_TEXTO, fuente);

    // Del más valioso al más común. `.rev()` invierte el orden.
    for (fila, &simbolo) in Simbolo::TODOS.iter().rev().enumerate() {
        let fy = y + 100.0 + fila as f32 * 50.0;
        for k in 0..3 {
            dibujar_simbolo(simbolo, x + 40.0 + k as f32 * 42.0, fy, 0.42, fuente);
        }
        texto(&format!("x{}", simbolo.pago_triple()), x + 175.0, fy + 10.0, 28.0, WHITE, fuente);
    }

    let fy = y + 100.0 + 6.0 * 50.0;
    for k in 0..2 {
        dibujar_simbolo(Simbolo::Cereza, x + 40.0 + k as f32 * 42.0, fy, 0.42, fuente);
    }
    texto("(2 de 3)", x + 104.0, fy + 7.0, 15.0, GRIS_TEXTO, fuente);
    texto(&format!("x{PAGO_DOS_CEREZAS}"), x + 175.0, fy + 10.0, 28.0, WHITE, fuente);
}

fn dibujar_controles(m: &Maquina, fuente: Option<&Font>) {
    texto(&format!("Créditos: {}", m.creditos), 60.0, 478.0, 34.0, WHITE, fuente);
    texto("Apuesta", 60.0, 518.0, 20.0, GRIS_TEXTO, fuente);

    let libre = !m.girando();
    boton(BOTON_MENOS, "-", DARKBLUE, libre, fuente);
    boton(BOTON_MAS, "+", DARKBLUE, libre, fuente);
    let centro_apuesta = (BOTON_MENOS.right() + BOTON_MAS.left()) / 2.0;
    texto_centrado(&m.apuesta.to_string(), centro_apuesta, 571.0, 38.0, DORADO, fuente);

    boton(BOTON_GIRAR, "GIRAR", RED, m.puede_girar(), fuente);
}

fn boton(r: Rect, etiqueta: &str, color: Color, activo: bool, fuente: Option<&Font>) {
    let encima = r.contains(mouse_position().into());
    let fondo = match (activo, encima) {
        (false, _) => DARKGRAY,
        (true, true) => Color { r: color.r + 0.15, g: color.g + 0.15, b: color.b + 0.15, a: 1.0 },
        (true, false) => color,
    };
    draw_rectangle(r.x, r.y, r.w, r.h, fondo);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, if activo { DORADO } else { GRAY });

    let tam = (r.h * 0.6).min(40.0);
    let color_texto = if activo { WHITE } else { LIGHTGRAY };
    texto_centrado(etiqueta, r.center().x, r.center().y + tam * 0.35, tam, color_texto, fuente);
}

fn dibujar_mensaje(m: &Maquina, fuente: Option<&Font>) {
    let y = 625.0;
    let cx = CENTRO_RODILLOS_X;
    match m.mensaje {
        Mensaje::Bienvenida => texto_centrado(
            "ESPACIO o GIRAR para jugar  ·  flechas ↑ ↓ para la apuesta",
            cx, y, 20.0, GRIS_TEXTO, fuente,
        ),
        Mensaje::Girando => texto_centrado("Girando...", cx, y, 24.0, WHITE, fuente),
        Mensaje::Premio(n) => {
            let color = if parpadeo(m) { YELLOW } else { DORADO };
            texto_centrado(&format!("¡Ganaste {n} créditos!"), cx, y, 32.0, color, fuente);
        }
        Mensaje::SinPremio => {
            texto_centrado("Sin premio esta vez. ¡Prueba otra vez!", cx, y, 22.0, WHITE, fuente)
        }
        Mensaje::SinCreditos => texto_centrado(
            "Te quedaste sin créditos. Pulsa R para empezar de nuevo.",
            cx, y, 22.0, Color { r: 1.0, g: 0.45, b: 0.45, a: 1.0 }, fuente,
        ),
    }
}

// ---------- Símbolos ----------

/// Dibuja un símbolo centrado en (cx, cy). `e` es la escala: 1.0 = tamaño normal.
pub fn dibujar_simbolo(s: Simbolo, cx: f32, cy: f32, e: f32, fuente: Option<&Font>) {
    match s {
        Simbolo::Cereza => {
            draw_line(cx - 12.0 * e, cy + 4.0 * e, cx + 2.0 * e, cy - 24.0 * e, 4.0 * e, DARKGREEN);
            draw_line(cx + 14.0 * e, cy + 6.0 * e, cx + 2.0 * e, cy - 24.0 * e, 4.0 * e, DARKGREEN);
            draw_triangle(
                vec2(cx + 2.0 * e, cy - 24.0 * e),
                vec2(cx + 24.0 * e, cy - 30.0 * e),
                vec2(cx + 13.0 * e, cy - 17.0 * e),
                GREEN,
            );
            for (dx, dy) in [(-13.0, 12.0), (14.0, 14.0)] {
                draw_circle(cx + dx * e, cy + dy * e, 14.0 * e, RED);
                draw_circle(cx + (dx - 4.0) * e, cy + (dy - 5.0) * e, 4.0 * e, PINK);
            }
        }
        Simbolo::Naranja => {
            draw_circle(cx, cy + 4.0 * e, 26.0 * e, ORANGE);
            draw_circle(cx - 9.0 * e, cy - 5.0 * e, 6.0 * e, Color { r: 1.0, g: 0.8, b: 0.45, a: 1.0 });
            draw_triangle(
                vec2(cx, cy - 20.0 * e),
                vec2(cx + 20.0 * e, cy - 30.0 * e),
                vec2(cx + 12.0 * e, cy - 16.0 * e),
                GREEN,
            );
        }
        Simbolo::Campana => {
            let oro = GOLD;
            draw_circle(cx, cy - 29.0 * e, 5.0 * e, oro);
            draw_circle(cx, cy - 8.0 * e, 19.0 * e, oro);
            draw_rectangle(cx - 19.0 * e, cy - 8.0 * e, 38.0 * e, 20.0 * e, oro);
            draw_rectangle(cx - 28.0 * e, cy + 10.0 * e, 56.0 * e, 8.0 * e, oro);
            draw_circle(cx, cy + 23.0 * e, 6.0 * e, BROWN);
            draw_rectangle(cx - 11.0 * e, cy - 14.0 * e, 5.0 * e, 20.0 * e, YELLOW);
        }
        Simbolo::Bar => {
            draw_rectangle(cx - 38.0 * e, cy - 18.0 * e, 76.0 * e, 36.0 * e, BLACK);
            draw_rectangle_lines(cx - 38.0 * e, cy - 18.0 * e, 76.0 * e, 36.0 * e, 3.0 * e, DORADO);
            texto_centrado("BAR", cx, cy + 10.0 * e, 28.0 * e, WHITE, fuente);
        }
        Simbolo::Diamante => {
            let arriba = vec2(cx, cy - 28.0 * e);
            let izquierda = vec2(cx - 26.0 * e, cy - 6.0 * e);
            let derecha = vec2(cx + 26.0 * e, cy - 6.0 * e);
            let abajo = vec2(cx, cy + 28.0 * e);
            draw_triangle(arriba, izquierda, derecha, Color { r: 0.65, g: 0.95, b: 1.0, a: 1.0 });
            draw_triangle(izquierda, derecha, abajo, Color { r: 0.15, g: 0.6, b: 0.95, a: 1.0 });
            let borde = Color { r: 0.05, g: 0.35, b: 0.7, a: 1.0 };
            for (a, b) in [(arriba, izquierda), (arriba, derecha), (izquierda, abajo), (derecha, abajo), (izquierda, derecha)] {
                draw_line(a.x, a.y, b.x, b.y, 2.0 * e, borde);
            }
        }
        Simbolo::Siete => {
            texto_centrado("7", cx + 3.0 * e, cy + 31.0 * e, 84.0 * e, MAROON, fuente);
            texto_centrado("7", cx, cy + 28.0 * e, 84.0 * e, RED, fuente);
        }
    }
}
