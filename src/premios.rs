//! Los símbolos del juego y la tabla de premios.
//!
//! Este módulo no dibuja nada: es pura lógica, así que se puede probar
//! con `cargo test` sin abrir ninguna ventana.

/// Los seis símbolos que pueden salir en un rodillo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Simbolo {
    Cereza,
    Naranja,
    Campana,
    Bar,
    Diamante,
    Siete,
}

impl Simbolo {
    /// Todos los símbolos, del más común al más raro.
    pub const TODOS: [Simbolo; 6] = [
        Simbolo::Cereza,
        Simbolo::Naranja,
        Simbolo::Campana,
        Simbolo::Bar,
        Simbolo::Diamante,
        Simbolo::Siete,
    ];

    /// Cuántas veces aparece el símbolo en cada rodillo.
    /// Más copias = sale más seguido. Hay 21 casillas por rodillo.
    pub fn copias(self) -> usize {
        match self {
            Simbolo::Cereza => 6,
            Simbolo::Naranja => 5,
            Simbolo::Campana => 4,
            Simbolo::Bar => 3,
            Simbolo::Diamante => 2,
            Simbolo::Siete => 1,
        }
    }

    /// Cuántas veces se multiplica la apuesta si salen tres iguales.
    pub fn pago_triple(self) -> u32 {
        match self {
            Simbolo::Cereza => 8,
            Simbolo::Naranja => 12,
            Simbolo::Campana => 15,
            Simbolo::Bar => 30,
            Simbolo::Diamante => 60,
            Simbolo::Siete => 150,
        }
    }
}

/// Premio de consolación: exactamente dos cerezas en la línea.
pub const PAGO_DOS_CEREZAS: u32 = 2;

/// Las 21 casillas de un rodillo, en orden (luego cada rodillo las mezcla).
pub fn tira_base() -> Vec<Simbolo> {
    Simbolo::TODOS
        .iter()
        .flat_map(|&simbolo| std::iter::repeat_n(simbolo, simbolo.copias()))
        .collect()
}

/// Calcula cuántos créditos gana una línea con la apuesta dada.
pub fn premio(linea: [Simbolo; 3], apuesta: u32) -> u32 {
    let [a, b, c] = linea;
    if a == b && b == c {
        return apuesta * a.pago_triple();
    }

    let cerezas = linea.iter().filter(|&&s| s == Simbolo::Cereza).count();
    if cerezas == 2 {
        apuesta * PAGO_DOS_CEREZAS
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::Simbolo::*;
    use super::*;

    #[test]
    fn tres_iguales_pagan_segun_la_tabla() {
        assert_eq!(premio([Siete, Siete, Siete], 2), 300);
        assert_eq!(premio([Cereza, Cereza, Cereza], 1), 8);
        assert_eq!(premio([Bar, Bar, Bar], 10), 300);
    }

    #[test]
    fn dos_cerezas_pagan_el_doble() {
        assert_eq!(premio([Cereza, Bar, Cereza], 5), 10);
    }

    #[test]
    fn sin_premio() {
        assert_eq!(premio([Siete, Siete, Bar], 10), 0);
        assert_eq!(premio([Cereza, Bar, Siete], 1), 0);
    }

    #[test]
    fn cada_rodillo_tiene_21_casillas() {
        assert_eq!(tira_base().len(), 21);
    }

    /// Recorre TODAS las combinaciones posibles (21 × 21 × 21 = 9261) y
    /// calcula cuánto devuelve el juego en promedio por cada crédito apostado.
    /// Es el "RTP" (return to player) de las máquinas reales.
    #[test]
    fn retorno_al_jugador_es_menor_que_100_por_ciento() {
        let tira = tira_base();
        let mut total = 0;
        for &a in &tira {
            for &b in &tira {
                for &c in &tira {
                    total += premio([a, b, c], 1);
                }
            }
        }
        let rtp = total as f64 / tira.len().pow(3) as f64;

        // De cada 100 créditos apostados, el juego devuelve ~95.8:
        // a la larga, la máquina siempre gana.
        assert!((rtp - 0.9576).abs() < 0.001, "RTP = {rtp}");
    }
}
