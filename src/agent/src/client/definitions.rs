use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
    thread::JoinHandle,
    time::{Duration, Instant},
};

use decode::{
    client_cache,
    definitions::{decode_loc_text, decode_varbit, Transforms, VarbitDef},
    locs::Unavailable,
};

const CONFIG_INDEX: u8 = 2;
const LOC_GROUP: u32 = 6;
const VARBIT_GROUP: u32 = 14;
const NULL_NAME: &str = "null";
const RETRY: Duration = Duration::from_secs(30);

pub struct Loc {
    pub name: Option<String>,
    pub decoration_height: u8,
    pub transforms: Option<Transforms>,
}

pub struct Definitions {
    pub locs: HashMap<u32, Loc>,
    pub varbits: HashMap<u32, VarbitDef>,
}

struct Loader {
    thread: Option<JoinHandle<()>>,
    stopped: bool,
}

static DEFINITIONS: OnceLock<Definitions> = OnceLock::new();
static LOADER: Mutex<Loader> = Mutex::new(Loader {
    thread: None,
    stopped: false,
});
static FAILED_AT: Mutex<Option<Instant>> = Mutex::new(None);

pub fn get() -> Result<&'static Definitions, Unavailable> {
    if let Some(definitions) = DEFINITIONS.get() {
        return Ok(definitions);
    }
    match FAILED_AT.lock().ok().and_then(|failed| *failed) {
        Some(at) if at.elapsed() < RETRY => Err(Unavailable::DefinitionsFailed),
        Some(_) => {
            start();
            Err(Unavailable::DefinitionsLoading)
        }
        None => Err(Unavailable::DefinitionsLoading),
    }
}

fn set_failed(at: Option<Instant>) {
    if let Ok(mut failed) = FAILED_AT.lock() {
        *failed = at;
    }
}

fn load() -> Result<Definitions, String> {
    let store = client_cache::open(std::process::id())?;
    let unreadable =
        |what: &str| format!("the cache in {} has no readable {what}", store.location());
    let locs = store
        .files(CONFIG_INDEX, LOC_GROUP)
        .ok_or_else(|| unreadable("loc definitions"))?
        .into_iter()
        .filter_map(|(id, data)| {
            let (def, text) = decode_loc_text(&data)?;
            let name = Some(text.name).filter(|n| !n.is_empty() && n != NULL_NAME);
            Some((
                id,
                Loc {
                    name,
                    decoration_height: def.decoration_height,
                    transforms: text.transforms,
                },
            ))
        })
        .collect();
    let varbits = store
        .files(CONFIG_INDEX, VARBIT_GROUP)
        .ok_or_else(|| unreadable("varbit definitions"))?
        .into_iter()
        .filter_map(|(id, data)| Some((id, decode_varbit(&data)?)))
        .collect();
    Ok(Definitions { locs, varbits })
}

pub fn start() {
    let Ok(mut loader) = LOADER.lock() else {
        return;
    };
    if loader.stopped || loader.thread.as_ref().is_some_and(|t| !t.is_finished()) {
        return;
    }
    if let Some(finished) = loader.thread.take() {
        let _ = finished.join();
    }
    set_failed(None);
    loader.thread = Some(std::thread::spawn(|| {
        let started = Instant::now();
        match std::panic::catch_unwind(load).unwrap_or_else(|_| Err("the decoder panicked".into()))
        {
            Ok(definitions) => {
                agent_log!(
                    "Read {} loc and {} varbit definitions from the cache in {:?}.",
                    definitions.locs.len(),
                    definitions.varbits.len(),
                    started.elapsed()
                );
                let _ = DEFINITIONS.set(definitions);
            }
            Err(error) => {
                agent_log!("Cannot read loc definitions from the cache: {error}.");
                set_failed(Some(Instant::now()));
            }
        }
    }));
}

pub fn stop() {
    let thread = LOADER.lock().ok().and_then(|mut loader| {
        loader.stopped = true;
        loader.thread.take()
    });
    if let Some(thread) = thread {
        let _ = thread.join();
    }
}
