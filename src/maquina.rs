//! El estado del juego: rodillos, créditos, apuesta y mensaje en pantalla.

use macroquad::rand::{ChooseRandom, gen_range};

use crate::premios::{Simbolo, premio, tira_base};
use crate::rodillo::Rodillo;

pub const CREDITOS_INICIALES: u32 = 100;
pub const APUESTA_MAXIMA: u32 = 10;

/// Lo que se muestra abajo de la máquina.
pub enum Mensaje {
    Bienvenida,
    Girando,
    Premio(u32),
    SinPremio,
    SinCreditos,
}

pub struct Maquina {
    pub rodillos: [Rodillo; 3],
    pub creditos: u32,
    pub apuesta: u32,
    pub mensaje: Mensaje,
    /// Segundos desde que empezó el juego (sirve para animar el parpadeo).
    pub tiempo: f32,
}

impl Maquina {
    pub fn nueva() -> Self {
        // `from_fn` crea el arreglo de 3 llamando a la función 3 veces.
        let rodillos = std::array::from_fn(|_| {
            let mut tira = tira_base();
            tira.shuffle(); // cada rodillo con su propio orden
            let inicio = gen_range(0, tira.len() as u32) as usize;
            Rodillo::new(tira, inicio)
        });

        Self {
            rodillos,
            creditos: CREDITOS_INICIALES,
            apuesta: 1,
            mensaje: Mensaje::Bienvenida,
            tiempo: 0.0,
        }
    }

    pub fn girando(&self) -> bool {
        self.rodillos.iter().any(Rodillo::girando)
    }

    pub fn puede_girar(&self) -> bool {
        !self.girando() && self.creditos >= self.apuesta && self.creditos > 0
    }

    /// Los tres símbolos de la línea central.
    pub fn linea(&self) -> [Simbolo; 3] {
        std::array::from_fn(|i| self.rodillos[i].simbolo_central())
    }

    pub fn subir_apuesta(&mut self) {
        if !self.girando() {
            // No se puede apostar más de lo que tienes ni más del máximo.
            let tope = APUESTA_MAXIMA.min(self.creditos.max(1));
            self.apuesta = (self.apuesta + 1).min(tope);
        }
    }

    pub fn bajar_apuesta(&mut self) {
        if !self.girando() {
            self.apuesta = self.apuesta.saturating_sub(1).max(1);
        }
    }

    pub fn girar(&mut self) {
        if !self.puede_girar() {
            return;
        }

        self.creditos -= self.apuesta;
        self.mensaje = Mensaje::Girando;

        for (i, rodillo) in self.rodillos.iter_mut().enumerate() {
            let objetivo = gen_range(0, rodillo.largo() as u32) as usize;
            // Cada rodillo gira un poco más que el anterior, así se
            // detienen uno tras otro, de izquierda a derecha.
            rodillo.girar(objetivo, 1 + i, 1.2 + 0.5 * i as f32);
        }
    }

    /// Empieza de nuevo, solo si te quedaste sin créditos.
    pub fn reiniciar(&mut self) {
        if !self.girando() && self.creditos == 0 {
            self.creditos = CREDITOS_INICIALES;
            self.apuesta = 1;
            self.mensaje = Mensaje::Bienvenida;
        }
    }

    pub fn actualizar(&mut self, dt: f32) {
        self.tiempo += dt;

        let mut alguno_se_detuvo = false;
        for rodillo in &mut self.rodillos {
            if rodillo.actualizar(dt) {
                alguno_se_detuvo = true;
            }
        }

        // Cuando se detiene el último rodillo, pagamos.
        if alguno_se_detuvo && !self.girando() {
            let ganado = premio(self.linea(), self.apuesta);
            self.creditos += ganado;

            self.mensaje = if ganado > 0 {
                Mensaje::Premio(ganado)
            } else if self.creditos == 0 {
                Mensaje::SinCreditos
            } else {
                Mensaje::SinPremio
            };

            // Si ya no te alcanza para la apuesta actual, la bajamos sola.
            if self.creditos > 0 && self.apuesta > self.creditos {
                self.apuesta = self.creditos;
            }
        }
    }
}
