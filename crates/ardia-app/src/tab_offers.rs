use ardia_engine::{EngineBackend, EngineWindowId, TabOffer};
use ardia_state::WindowId;
use ardia_state::windows::WindowKind;

use crate::coordinator::AppCoordinator;

fn adopts_engine_offers(backend: EngineBackend) -> bool {
    matches!(backend, EngineBackend::Linux | EngineBackend::Windows)
}

fn adopted_count(backend: EngineBackend) -> &'static str {
    match backend {
        EngineBackend::Windows => "windows_engine_tabs_adopted",
        _ => "linux_engine_tabs_adopted",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OfferPrivacy {
    Regular,
    Private,
    Unknown,
}

impl AppCoordinator {
    pub(crate) fn finish_adopting_offer(&self, tab: ardia_engine::EngineTabId, inserted: bool) {
        if self.bridge.lock().adopting_offers.remove(&tab) && inserted {
            ardia_telemetry::counts::count(adopted_count(self.backend()));
        }
    }

    pub(crate) fn take_tab_offer(&self, offer: TabOffer) {
        if !adopts_engine_offers(self.backend()) {
            log::info!(
                "the engine offered a tab for {} that this host doesn't adopt",
                offer.url
            );
            return;
        }
        let Some(engine) = self.engine() else {
            return;
        };
        let refuse = |why: &str| {
            if let Err(problem) = engine.refuse_offer(&offer.id) {
                log::debug!("an offered tab ({why}) couldn't be refused: {problem}");
            }
        };
        let Some((engine_window, window)) = self.window_for_offer(&offer) else {
            log::info!("the engine offered a tab while no Ardia window takes tabs");
            refuse("no window");
            return;
        };
        match engine.adopt_offer(engine_window, &offer.id) {
            Ok(tab) => {
                self.bridge.lock().adopting_offers.insert(tab);
                log::info!("{tab}, which Chromium opened on its own, is joining {window}");
            }
            Err(problem) => {
                log::warn!("a tab Chromium opened couldn't join {window}: {problem}");
                refuse("adoption failed");
            }
        }
    }

    fn offer_privacy(&self, offer: &TabOffer) -> OfferPrivacy {
        let Some(profile) = offer.profile_id else {
            return OfferPrivacy::Regular;
        };
        match self.profile_owner(profile) {
            Some(known) if known.owner.is_private() => OfferPrivacy::Private,
            Some(_) => OfferPrivacy::Regular,
            None => OfferPrivacy::Unknown,
        }
    }

    pub(crate) fn window_for_offer(&self, offer: &TabOffer) -> Option<(EngineWindowId, WindowId)> {
        let privacy = self.offer_privacy(offer);
        let fits = move |kind: WindowKind| match privacy {
            OfferPrivacy::Regular => kind.has_tabs() && kind != WindowKind::Incognito,
            OfferPrivacy::Private => kind == WindowKind::Incognito,
            OfferPrivacy::Unknown => false,
        };
        let takes_tabs =
            |engine_window: EngineWindowId| self.attached_window_of_kind(engine_window, fits);
        offer
            .window
            .and_then(takes_tabs)
            .or_else(|| {
                self.window_for_new_tabs(offer.profile_id)
                    .and_then(takes_tabs)
            })
            .or_else(|| {
                (privacy == OfferPrivacy::Regular)
                    .then(|| self.front_regular_window_taking_tabs())
                    .flatten()
            })
    }

    fn attached_window_of_kind(
        &self,
        engine_window: EngineWindowId,
        wanted: impl Fn(WindowKind) -> bool,
    ) -> Option<(EngineWindowId, WindowId)> {
        let window = self.state_window(engine_window)?;
        self.store()
            .snapshot()
            .window(window.as_str())
            .is_some_and(|shown| wanted(shown.kind))
            .then_some((engine_window, window))
    }

    fn front_regular_window_taking_tabs(&self) -> Option<(EngineWindowId, WindowId)> {
        let state = self.store().snapshot();
        let bridge = self.bridge.lock();
        state
            .focus_order
            .iter()
            .chain(state.window_order.iter())
            .filter(|id| {
                state.window(id.as_str()).is_some_and(|shown| {
                    shown.kind.has_tabs() && shown.kind != WindowKind::Incognito
                })
            })
            .find_map(|id| {
                bridge
                    .windows
                    .by_left(id)
                    .map(|engine| (*engine, id.clone()))
            })
    }
}
