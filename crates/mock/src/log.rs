//! Requisições recebidas, só em memória.
use bytes::Bytes;
use serde::Serialize;
use std::{
    collections::VecDeque,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const MAX_ENTRIES: usize = 200;
const MAX_BYTES: usize = 50 * 1024 * 1024;

pub type Headers = Vec<(String, String)>;

#[derive(Clone)]
pub struct Entry {
    pub id: u64,
    time: u64,
    started: Instant,
    pub method: String,
    /// Caminho com a query, como chegou.
    pub target: String,
    pub headers: Headers,
    pub body: Bytes,
    matched: bool,
    duration_ms: Option<u64>,
    reply: Option<(u16, Headers, Bytes)>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub id: u64,
    /// Milissegundos desde 1970.
    pub time: u64,
    pub method: String,
    pub target: String,
    pub matched: bool,
    /// Sem status e com duração: o cliente desistiu antes da resposta.
    pub status: Option<u16>,
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Detail {
    pub headers: Headers,
    pub body: String,
    /// O corpo não é texto; `body` é só uma aproximação.
    pub binary: bool,
    pub reply_headers: Headers,
    pub reply_body: String,
}

#[derive(Default)]
pub struct Log {
    entries: VecDeque<Entry>,
    last_id: u64,
}

impl Log {
    pub fn add(
        &mut self,
        method: String,
        target: String,
        headers: Headers,
        body: Bytes,
        matched: bool,
    ) -> u64 {
        self.last_id += 1;
        self.entries.push_back(Entry {
            id: self.last_id,
            time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as u64),
            started: Instant::now(),
            method,
            target,
            headers,
            body,
            matched,
            duration_ms: None,
            reply: None,
        });
        self.trim();
        self.last_id
    }

    pub fn finish(&mut self, id: u64, reply: Option<(u16, Headers, Bytes)>) {
        if let Some(entry) = self
            .entries
            .iter_mut()
            .find(|e| e.id == id && e.duration_ms.is_none())
        {
            entry.duration_ms = Some(entry.started.elapsed().as_millis() as u64);
            entry.reply = reply;
            self.trim();
        }
    }

    pub fn abandon_pending(&mut self) {
        for entry in self.entries.iter_mut().filter(|e| e.duration_ms.is_none()) {
            entry.duration_ms = Some(entry.started.elapsed().as_millis() as u64);
        }
    }

    fn trim(&mut self) {
        let size = |e: &Entry| e.body.len() + e.reply.as_ref().map_or(0, |r| r.2.len());
        let mut total: usize = self.entries.iter().map(size).sum();
        while self.entries.len() > MAX_ENTRIES || (total > MAX_BYTES && self.entries.len() > 1) {
            total -= self.entries.pop_front().as_ref().map_or(0, size);
        }
    }

    pub fn get(&self, id: u64) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn summaries(&self) -> Vec<Summary> {
        let summary = |e: &Entry| Summary {
            id: e.id,
            time: e.time,
            method: e.method.clone(),
            target: e.target.clone(),
            matched: e.matched,
            status: e.reply.as_ref().map(|r| r.0),
            duration_ms: e.duration_ms,
        };
        self.entries.iter().rev().map(summary).collect()
    }
}

impl From<&Entry> for Detail {
    fn from(entry: &Entry) -> Self {
        let (reply_headers, reply_body) = entry
            .reply
            .as_ref()
            .map(|(_, h, b)| (h.clone(), lossy(b)))
            .unwrap_or_default();
        Detail {
            headers: entry.headers.clone(),
            body: lossy(&entry.body),
            binary: std::str::from_utf8(&entry.body).is_err(),
            reply_headers,
            reply_body,
        }
    }
}

pub fn lossy(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_newest_within_count_and_size() {
        let mut log = Log::default();
        let mut add = |size| log.add("GET".into(), "/".into(), vec![], Bytes::from(vec![0; size]), true);
        for _ in 0..MAX_ENTRIES + 5 {
            add(1);
        }
        add(MAX_BYTES - 10);
        let all = log.summaries();
        assert_eq!((all.len(), all[0].id), (11, MAX_ENTRIES as u64 + 6));
    }
}
