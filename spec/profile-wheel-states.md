# Profile wheel states

Every state the sidebar profile switcher and its wheel can be in, so a change is checked against all of them. Code lives in `crates/ardia-ui/src/sidebar/footer.rs` (dots row) and `crates/ardia-ui/src/sidebar/profile_wheel.rs` (wheel). Status says how each row is held today.

Status key: **Test** means a unit test pins it. **Code** means the code handles it but no test pins it. **Gap** means it is wrong or missing today. **Manual** means only a look in Ardia Dev proves it.

## 1. When the switcher shows at all

| State | Expected | Status |
| --- | --- | --- |
| One profile | No dots, no wheel | Code (`dots_shown`, `count < 2`) |
| Two to seven profiles | Arc is centered, no scrolling | Test (`scroll_bounds(4, 3.0)`) |
| Eight or more profiles | Wheel scrolls, opens on the active profile | Test |
| Incognito window | No dots, no wheel | Code |
| "Show profile dots" off | No dots, no wheel | Code |
| Minimalism hides sidebar parts | No dots, no wheel | Code |
| Theme hides `profile` | No dots, no wheel | Code |
| Too many profiles to fit the row | Row hidden, no wheel, any reorder cancelled | Code (`fitted_cells` is `None`) |
| Sidebar collapsed or hidden | Nothing; the wheel closes | Manual |
| Horizontal tabs | No footer; profile pill in the tab strip opens a menu | Code |

## 2. Footer layout around the dots

| State | Expected | Status |
| --- | --- | --- |
| Dots only | Row centered | Manual |
| Downloads button in the footer | Row shifts right of it; wheel keeps left of it (`keep_left`) | Manual |
| Update button in the footer | Same as downloads | Manual |
| Address field at the bottom | Wheel and blur centre stay on the dots row | Gap: the page blur centres at `FOOTER_HEIGHT / 2` below the column, so the extra band moves it off the dots |
| Plugin footer band | Same as above | Gap, same cause |
| Narrow sidebar (160 to 190pt) | Fewer slots per side, tiles never squeeze | Test |
| Wide sidebar (400pt) | Three slots per side | Test |
| Sidebar on the right | Arc mirrors correctly, labels stay inside the window | Manual |
| Floating or peek sidebar | Wheel stays inside the sidebar, peek does not hide while the wheel is open | Manual |

## 3. Dots: icons and faces

| State | Expected | Status |
| --- | --- | --- |
| Emoji icon | 17pt glyph | Code |
| No icon | 13pt bold letter | Code |
| Mix of emoji and letters | Same tile size, glyphs centered | Manual |
| Active profile | Small dot under its tile | Code |
| Profile color | Tile tinted toward the profile swatch | Code |
| Long profile name | Label readable, not cut by the page edge | Gap: the label is 200pt wide and centered on the tile, so an end tile's label can run past the sidebar under the web page |

## 4. Opening and closing

| State | Expected | Status |
| --- | --- | --- |
| Pointer rests on the dots | Opens after 50ms | Code |
| Pointer crosses the dots on the way somewhere | Does not open | Gap: 50ms opens on a fly-by; check against downloads and update buttons |
| Pointer leaves the wheel | Closes after 160ms | Code |
| Pointer leaves the window | Closes (GPUI sends hover-out on mouse exit) | Code |
| Click a tile | Switches profile, wheel closes | Code |
| Click the active tile | Closes, no switch animation | Manual |
| Right-click a tile | Profile context menu; wheel closes once the pointer moves to the menu | Manual |
| Reorder drag on the dots | Wheel closes and stays closed during the drag | Code (`allowed`) |
| Tab dragged over the footer | Wheel closes and stays closed | Code (`allowed`) |
| Profile switched by shortcut while the wheel is open | Active dot moves, wheel stays put | Manual |
| Profile added or deleted while open | Wheel rebuilds with no stale tile lit | Code (`settle` resets, `follow_pointer` bounds the index) |

## 5. Hover, scroll, label

| State | Expected | Status |
| --- | --- | --- |
| Hover a tile | Tile swells about a fixed pivot, label above it | Code |
| Move between tiles | Only the tile under the pointer is lit | Code |
| Scroll with the pointer still | Label hides while spinning; the tile under the pointer lights up after the next pointer move | Test (`scrolling_hides_the_label_until_the_pointer_lands_again`) |
| Hovered tile scrolls into the faded end | It lets go of the label | Test (`a_tile_scrolled_into_the_faded_end_lets_go_of_its_label`) |
| Faded end tiles | Blurred, not clickable | Code |
| Mouse wheel (line deltas) | One notch turns one profile | Test |
| Trackpad (pixel deltas) | Follows the fingers, snaps 120ms after release | Code |
| Scroll past either end | Rubber-bands at most 0.45 slot, snaps back | Code |
| Tab indicator pill under the wheel | Blurred and faded out fully | Manual |

## 6. Look

| State | Expected | Status |
| --- | --- | --- |
| Glass on, dark | Painted glass tiles, page blur radiates from the dots | Manual |
| Glass on, light | Same, light glass | Manual |
| Glass off | Solid tile wash with hairline | Manual |
| Increase Contrast | Hairline visible, text 4.5:1 | Manual |
| Reduce Transparency | Solid tiles, no blur | Manual |
| Saturated custom theme | Tiles and label readable | Manual |
| Linux and Windows | Wheel works; the radial blur is skipped (renderer ignores `focus`) | Manual |

## 7. Motion and access

| State | Expected | Status |
| --- | --- | --- |
| Reduce Motion | Wheel appears and leaves without the fan-out or springs | Gap: the wheel never reads `reduce_motion` |
| Keyboard | Tiles reachable by keyboard, arrows move, Return switches | Gap: tiles are a11y buttons but take no focus |
| VoiceOver | Each tile reads its profile name | Code (`a11y_button`) |
| Two windows | Each window has its own wheel state | Code (keyed by window id) |
