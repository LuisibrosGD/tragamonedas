//! Un rodillo: una tira de símbolos que gira y se detiene en uno elegido.

use crate::premios::Simbolo;

pub struct Rodillo {
    tira: Vec<Simbolo>,
    /// Qué casilla está en la línea central. Tiene decimales mientras gira:
    /// 3.5 significa "a mitad de camino entre la casilla 3 y la 4".
    posicion: f32,
    // Datos de la animación actual.
    inicio: f32,
    distancia: f32,
    duracion: f32,
    tiempo: f32,
    girando: bool,
}

impl Rodillo {
    pub fn new(tira: Vec<Simbolo>, posicion: usize) -> Self {
        Self {
            posicion: (posicion % tira.len()) as f32,
            tira,
            inicio: 0.0,
            distancia: 0.0,
            duracion: 1.0,
            tiempo: 0.0,
            girando: false,
        }
    }

    pub fn largo(&self) -> usize {
        self.tira.len()
    }

    pub fn girando(&self) -> bool {
        self.girando
    }

    /// Empieza a girar: da `vueltas` completas y se detiene en la casilla
    /// `objetivo` después de `duracion` segundos.
    ///
    /// El resultado se decide AQUÍ, al empezar. La animación solo lo muestra.
    pub fn girar(&mut self, objetivo: usize, vueltas: usize, duracion: f32) {
        let largo = self.largo();
        let actual = self.indice_central();
        let avance = (objetivo % largo + largo - actual) % largo;

        self.inicio = actual as f32;
        self.posicion = self.inicio;
        self.distancia = (vueltas * largo + avance) as f32;
        self.duracion = duracion;
        self.tiempo = 0.0;
        self.girando = true;
    }

    /// Avanza la animación `dt` segundos.
    /// Devuelve `true` solo en el momento exacto en que el rodillo se detiene.
    pub fn actualizar(&mut self, dt: f32) -> bool {
        if !self.girando {
            return false;
        }

        self.tiempo += dt;
        let t = (self.tiempo / self.duracion).min(1.0);
        // "Ease out": rápido al principio y frena suave al final.
        let suavizado = 1.0 - (1.0 - t).powi(3);
        self.posicion = self.inicio + self.distancia * suavizado;

        if t >= 1.0 {
            self.posicion = (self.inicio + self.distancia).round() % self.largo() as f32;
            self.girando = false;
            return true;
        }
        false
    }

    pub fn indice_central(&self) -> usize {
        self.posicion.round() as usize % self.largo()
    }

    pub fn simbolo_central(&self) -> Simbolo {
        self.tira[self.indice_central()]
    }

    /// Los símbolos que se ven (y los de los bordes), cada uno con su
    /// desplazamiento respecto a la línea central, medido en casillas:
    /// 0 = en la línea, -1 = una casilla arriba, 1 = una abajo.
    pub fn visibles(&self) -> Vec<(f32, Simbolo)> {
        let largo = self.largo() as i64;
        let base = self.posicion.floor();
        let fraccion = self.posicion - base;

        (-2..=2_i64)
            .map(|k| {
                // `rem_euclid` es un módulo que nunca da negativo.
                let indice = (base as i64 + k).rem_euclid(largo) as usize;
                (fraccion - k as f32, self.tira[indice])
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::premios::tira_base;

    #[test]
    fn se_detiene_en_la_casilla_elegida() {
        let tira = tira_base();
        let mut rodillo = Rodillo::new(tira.clone(), 0);

        rodillo.girar(7, 2, 1.0);
        assert!(!rodillo.actualizar(0.5));
        assert!(rodillo.girando());

        assert!(rodillo.actualizar(0.6));
        assert!(!rodillo.girando());
        assert_eq!(rodillo.indice_central(), 7);
        assert_eq!(rodillo.simbolo_central(), tira[7]);
    }

    #[test]
    fn puede_girar_varias_veces() {
        let mut rodillo = Rodillo::new(tira_base(), 20);
        for objetivo in [3, 3, 0, 20, 11] {
            rodillo.girar(objetivo, 1, 0.5);
            rodillo.actualizar(1.0);
            assert_eq!(rodillo.indice_central(), objetivo);
        }
    }

    #[test]
    fn el_simbolo_visible_del_centro_es_el_central() {
        let rodillo = Rodillo::new(tira_base(), 5);
        let centro = rodillo
            .visibles()
            .into_iter()
            .find(|(desplazamiento, _)| *desplazamiento == 0.0)
            .unwrap();
        assert_eq!(centro.1, rodillo.simbolo_central());
    }
}
