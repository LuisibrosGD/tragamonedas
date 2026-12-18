// En la versión final (--release) no abre la ventana negra de consola.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod dibujo;
mod maquina;
mod premios;
mod rodillo;

use macroquad::prelude::*;

use dibujo::{ALTO, ANCHO, BOTON_GIRAR, BOTON_MAS, BOTON_MENOS};
use maquina::Maquina;

/// Configuración de la ventana.
fn configuracion() -> Conf {
    Conf {
        window_title: "Tragamonedas".to_string(),
        window_width: ANCHO as i32,
        window_height: ALTO as i32,
        window_resizable: false,
        ..Default::default()
    }
}

// `#[macroquad::main]` crea la ventana y ejecuta esta función `async`.
#[macroquad::main(configuracion)]
async fn main() {
    // Semilla aleatoria distinta en cada partida (la hora actual).
    macroquad::rand::srand(macroquad::miniquad::date::now() as u64);

    // Arial Negrita de Windows, para que se vean las tildes y la ñ.
    // Si no se encuentra, `.ok()` da None y se usa la fuente por defecto.
    let fuente = load_ttf_font("C:/Windows/Fonts/arialbd.ttf").await.ok();

    let mut maquina = Maquina::nueva();

    // El "bucle del juego": leer entrada → actualizar → dibujar, 60 veces por segundo.
    loop {
        manejar_entrada(&mut maquina);
        maquina.actualizar(get_frame_time());
        dibujo::pantalla(&maquina, fuente.as_ref());
        next_frame().await;
    }
}

fn manejar_entrada(m: &mut Maquina) {
    let clic = is_mouse_button_pressed(MouseButton::Left);
    let raton: Vec2 = mouse_position().into();
    let clic_en = |boton: Rect| clic && boton.contains(raton);

    if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) || clic_en(BOTON_GIRAR) {
        m.girar();
    }
    if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Right) || clic_en(BOTON_MAS) {
        m.subir_apuesta();
    }
    if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::Left) || clic_en(BOTON_MENOS) {
        m.bajar_apuesta();
    }
    if is_key_pressed(KeyCode::R) {
        m.reiniciar();
    }
}
