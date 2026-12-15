//! Aviso de requisição do MockServer, limitado para não inundar o sistema em uma rajada.
use std::time::{Duration, Instant};

const GAP: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Notices {
    last: Option<Instant>,
    skipped: usize,
}

impl Notices {
    /// O texto do aviso, ou `None` se outro saiu há menos de 10 segundos.
    /// Só o método: o caminho também pode trazer segredo (`/bot<token>/...`), e o Windows guarda as notificações em disco.
    // shortcut: as últimas requisições de uma rajada ficam só no log, sem aviso; agendar um aviso de fechamento se fizer falta.
    pub fn next(&mut self, now: Instant, method: &str) -> Option<String> {
        if self.last.is_some_and(|last| now.duration_since(last) < GAP) {
            self.skipped += 1;
            return None;
        }
        self.last = Some(now);
        Some(match std::mem::take(&mut self.skipped) {
            0 => format!("{method} recebido"),
            n => format!("{method} recebido (+{n} desde o último aviso)"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_bursts() {
        let start = Instant::now();
        let at = |s| start + Duration::from_secs(s);
        let mut notices = Notices::default();
        assert_eq!(notices.next(at(0), "POST").as_deref(), Some("POST recebido"));
        assert_eq!(notices.next(at(3), "GET"), None);
        assert_eq!(notices.next(at(9), "GET"), None);
        assert_eq!(
            notices.next(at(10), "GET").as_deref(),
            Some("GET recebido (+2 desde o último aviso)")
        );
        assert_eq!(notices.next(at(25), "PUT").as_deref(), Some("PUT recebido"));
    }
}
