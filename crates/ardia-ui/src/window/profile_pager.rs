use std::sync::Arc;
use std::time::Instant;

use ardia_state::{BrowserState, ProfileId};
use gpui::{BackdropLayerSpec, WindowAppearance};

use crate::look::Look;
use crate::window::backdrop::CROSS_FADE;
use crate::window::motion::Curve;

pub const PAGE_SLIDE: f32 = 24.0;
pub const PAGE_FLOOR: f32 = 0.35;

#[cfg(test)]
mod switch_motion;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Drive {
    Pager { target: f32, span: f32, toward: f32 },
    Clock { start: Instant, toward: f32 },
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProfilePage {
    drive: Option<Drive>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PagePose {
    pub offset: f32,
    pub alpha: f32,
}

impl PagePose {
    pub const REST: PagePose = PagePose {
        offset: 0.0,
        alpha: 1.0,
    };

    fn arriving(toward: f32, left: f32) -> PagePose {
        PagePose {
            offset: toward * PAGE_SLIDE * left,
            alpha: 1.0 - (1.0 - PAGE_FLOOR) * left,
        }
    }

    pub fn moving(&self) -> bool {
        *self != PagePose::REST
    }
}

impl ProfilePage {
    pub fn follow_pager(&mut self, from: f32, target: f32) {
        let travel = target - from;
        self.drive = (travel.abs() > f32::EPSILON).then(|| Drive::Pager {
            target,
            span: travel.abs().max(1.0),
            toward: travel.signum(),
        });
    }

    pub fn follow_clock(&mut self, toward: f32, now: Instant) {
        self.drive = Some(Drive::Clock { start: now, toward });
    }

    pub fn land(&mut self) {
        self.drive = None;
    }

    pub fn pose(&mut self, pager: Option<f32>, now: Instant) -> PagePose {
        let arriving = match self.drive {
            None => None,
            Some(Drive::Pager {
                target,
                span,
                toward,
            }) => pager.map(|position| (toward, (target - position) * toward / span)),
            Some(Drive::Clock { start, toward }) => {
                let t =
                    now.saturating_duration_since(start).as_secs_f32() / CROSS_FADE.as_secs_f32();
                (t < 1.0).then(|| (toward, 1.0 - Curve::EaseOut.apply(t)))
            }
        };
        match arriving {
            Some((toward, left)) if left > 0.0 => PagePose::arriving(toward, left.min(1.0)),
            _ => {
                self.land();
                PagePose::REST
            }
        }
    }
}

type PageLook = (BackdropLayerSpec, gpui::BackdropGradients);

#[derive(Clone, Debug, Default)]
pub struct NeighbourLooks(Vec<(ProfileId, PageLook)>);

impl NeighbourLooks {
    pub fn get(&self, profile: &ProfileId) -> Option<PageLook> {
        self.0
            .iter()
            .find(|(id, _)| id == profile)
            .map(|(_, look)| *look)
    }

    pub fn keep(&mut self, profile: ProfileId, look: PageLook) {
        self.0.retain(|(id, _)| *id != profile);
        self.0.push((profile, look));
    }

    pub fn tinting(&self) -> bool {
        !self.0.is_empty()
    }

    pub fn forget(&mut self) {
        self.0.clear();
    }
}

pub fn neighbour_backdrop(
    state: &BrowserState,
    window: &str,
    profile: &ProfileId,
    appearance: WindowAppearance,
    active: bool,
    frame: [f32; 4],
    viewport: [f32; 2],
) -> Option<PageLook> {
    let mut shown = state.clone();
    let mut windows = (*shown.windows).clone();
    let listed = windows.get_mut(window)?;
    let mut moved = (**listed).clone();
    moved.profile_id = profile.clone();
    *listed = Arc::new(moved);
    shown.windows = Arc::new(windows);
    let look = Look::new(&shown, window, appearance);
    let [width, height, x, y] = frame;
    Some((
        look.backdrop_in(active, [width, height], [x, y]),
        look.backdrop_gradients(viewport),
    ))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_page_arrives_on_the_pagers_own_value() {
        let now = Instant::now();
        let mut page = ProfilePage::default();
        page.follow_pager(0.0, 1.0);
        assert_eq!(page.pose(Some(0.0), now), PagePose::arriving(1.0, 1.0));
        assert_eq!(page.pose(Some(0.75), now), PagePose::arriving(1.0, 0.25));
        assert_eq!(page.pose(Some(1.0), now), PagePose::REST);
        assert_eq!(page.pose(Some(0.5), now), PagePose::REST);
    }

    #[test]
    fn a_pager_that_overshoots_leaves_the_page_at_rest() {
        let now = Instant::now();
        let mut page = ProfilePage::default();
        page.follow_pager(2.0, 1.0);
        assert_eq!(page.pose(Some(1.5), now), PagePose::arriving(-1.0, 0.5));
        assert_eq!(page.pose(Some(0.98), now), PagePose::REST);
    }

    #[test]
    fn a_long_jump_spreads_the_slide_over_every_page() {
        let now = Instant::now();
        let mut page = ProfilePage::default();
        page.follow_pager(0.0, 3.0);
        assert_eq!(page.pose(Some(1.5), now), PagePose::arriving(1.0, 0.5));
    }

    #[test]
    fn a_hidden_sidebar_lands_the_page_with_the_backdrop_fade() {
        let now = Instant::now();
        let mut page = ProfilePage::default();
        page.follow_clock(-1.0, now);
        assert_eq!(page.pose(None, now), PagePose::arriving(-1.0, 1.0));
        let midway = page.pose(None, now + CROSS_FADE / 2);
        assert!(midway.offset < 0.0 && midway.offset > -PAGE_SLIDE);
        assert_eq!(page.pose(None, now + CROSS_FADE), PagePose::REST);
        assert_eq!(page.pose(None, now + Duration::ZERO), PagePose::REST);
    }
}
