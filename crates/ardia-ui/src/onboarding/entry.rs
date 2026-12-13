use super::{Flow, OnboardingRecord, Source, Step};

pub(super) fn flow(record: Option<&OnboardingRecord>, picker: bool) -> Flow {
    let source = record
        .and_then(|r| r.source.as_deref())
        .and_then(Source::from_key);
    let preset = record
        .and_then(|r| r.preset.as_deref())
        .and_then(Source::from_key);
    let mut flow = match record {
        Some(saved) if saved.completed => Flow::redo(source, preset),
        Some(saved) if saved.step.is_some() => Flow::resume(
            saved.step.as_deref().and_then(Step::from_key),
            source,
            preset,
        ),
        _ => Flow::new(),
    };
    if picker && flow.step == Step::Intro {
        flow.step = Step::Source;
    }
    flow
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_handoff_opens_the_picker_once_and_preserves_redo_choices() {
        let mut saved = OnboardingRecord {
            completed: true,
            step: Some(Step::Outro.key().into()),
            source: Some(Source::Chrome.key().into()),
            preset: Some(Source::Chrome.key().into()),
        };
        let redo = flow(Some(&saved), true);
        assert_eq!(redo.step, Step::Source);
        assert!(redo.redo);
        assert_eq!(redo.source, Some(Source::Chrome));
        assert_eq!(redo.preset, Source::Chrome);
        assert!(!redo.prefill_preset);
        assert_eq!(flow(None, true).step, Step::Source);
        saved.completed = false;
        saved.step = Some(Step::Pins.key().into());
        assert_eq!(flow(Some(&saved), true).step, Step::Pins);
    }
}
