# Accessibility audit

How to check step 7 of [SKILL.md](SKILL.md) on a running build, and the
GPUI calls that fix what it finds. GPUI 0.3 exposes an accessibility tree
to VoiceOver through AccessKit. GPUI Kit's controls fill it on their own;
plain `div`s you build appear in it only with an id and a `role`.

## Contents

- Run the audit
- Keyboard
- VoiceOver
- Custom controls
- Color and contrast
- Motion and transparency
- Text size

## Run the audit

1. Build and open the app: `cargo xtask build --open`.
2. Open Accessibility Inspector: `open -a "Accessibility Inspector"` (it
   ships with Xcode). Pick the app as the target, open the Audit tab, and
   run the audit on each new view. Elements without a role do not show up
   at all: that is the first thing to fix.
3. Turn on keyboard navigation: System Settings > Keyboard > Keyboard
   navigation. Run the whole flow with Tab, arrows, Return, Escape, and
   Space.
4. Turn on VoiceOver with Command-F5. Move with Control-Option and the
   arrow keys. Run the flow again, listening.
5. In System Settings > Accessibility > Display, turn on Increase
   Contrast and Reduce Motion one at a time. Look at each new view in
   light and dark mode.
6. In tests, `ElementSnapshot` (GPUI Kit's test support) reads the same
   roles, labels, and values, so a test can assert them.

Done when the audit shows no issues for the new views and both runs
finish the flow without the mouse.

## Keyboard

- Every step of the flow is reachable with the keyboard, in reading order.
  Focusable elements take part in Tab order with
  `focus_handle.tab_index(n).tab_stop(true)` where the order differs from
  the layout.
- Focused elements show it: `.focus_visible(|style| style.border_2().border_color(cx.theme().ring))`
  shows a ring only for keyboard focus, never after a click.
- The default button responds to Return, Cancel to Escape (GPUI Kit's
  dialogs do this).
- A new item gets focus so people can type at once.

## VoiceOver

- Every element people can act on has an id, a `role`, and an
  `aria_label`. GPUI Kit's `Button`, `Switch`, `Input`, `Checkbox`, and
  `TabBar` set these from their label.
- An icon-only button gets a label that names the action
  (`Button::new("new").icon(IconName::Plus).tooltip("New Item (⌘N)")`
  labels it from the tooltip); add `.aria_label("New Item")` where it does
  not.
- A row reads as one item: put `role(Role::ListItem)`, the label, and
  `aria_selected(selected)` on the row, not on its parts.
- Shortcuts: `.aria_keyshortcuts("Command-N")` on the button tells
  VoiceOver about the binding.
- Section titles are headings: `.role(Role::Heading).aria_level(2)`.
- Decorative images and icons get no role.
- A change people cannot see happen (a background save, a count after a
  filter) goes through a `LiveRegion`, which VoiceOver reads when its text
  changes.

## Custom controls

Every custom control answers four questions for VoiceOver (WWDC26-220):
what it is (`role`), its name (`aria_label`), its value (`aria_value`,
`aria_numeric_value`), and how to change it (`on_a11y_action`). The same
changes run from the keyboard through actions.

```rust
use gpui_kit::*;
use gpui_kit::component::{ActiveTheme as _, h_flex, live_region::LiveRegion};

actions!(volume, [Louder, Softer, Mute]);

pub struct Volume {
    level: f64, // 0.0 ..= 1.0
    focus: FocusHandle,
}

impl Volume {
    fn set(&mut self, level: f64, cx: &mut Context<Self>) {
        self.level = level.clamp(0., 1.);
        cx.notify();
    }
    fn percent(&self) -> String {
        format!("{:.0}%", self.level * 100.)
    }
}

impl Render for Volume {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let level = self.level;
        let fill = cx.theme().primary;
        let track = cx.theme().muted;
        h_flex()
            .id("volume")
            .key_context("Volume")                       // bind "up"/"right" to Louder, "down"/"left" to Softer
            .track_focus(&self.focus)
            .focus_visible(|style| style.border_2().border_color(cx.theme().ring))
            .role(Role::Slider)                          // 1. what it is
            .aria_label("Volume")                        // 2. its name
            .aria_numeric_value(level * 100.)            // 3. its value
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(100.)
            .aria_numeric_value_step(10.)
            .aria_value(self.percent())
            .on_a11y_action(AccessibleAction::Increment, {   // 4. how to change it
                let this = cx.entity().downgrade();
                move |_, _, cx| { let _ = this.update(cx, |this, cx| this.set(this.level + 0.1, cx)); }
            })
            .on_a11y_action(AccessibleAction::Decrement, {
                let this = cx.entity().downgrade();
                move |_, _, cx| { let _ = this.update(cx, |this, cx| this.set(this.level - 0.1, cx)); }
            })
            .on_action(cx.listener(|this, _: &Louder, _, cx| this.set(this.level + 0.1, cx)))
            .on_action(cx.listener(|this, _: &Softer, _, cx| this.set(this.level - 0.1, cx)))
            .on_action(cx.listener(|this, _: &Mute, _, cx| this.set(0., cx)))
            .w(px(160.))
            .h(px(20.))
            .rounded(px(4.))
            .bg(track)
            .child(div().h_full().w(relative(level as f32)).rounded(px(4.)).bg(fill))
            .child(LiveRegion::new("volume-status", self.percent()))   // announced when it changes
    }
}
```

A two-axis control (a color square, a position pad) gets four actions,
"Move Up", "Move Down", "Move Left", "Move Right", with a fixed step that
stops at the edges.

## Color and contrast

- Status color always comes with an icon or a word.
- Body text contrast is at least 4.5 to 1 against its background, in light
  and dark mode. Aim for 7 to 1 for small text in custom colors.
- Increase Contrast: read it at launch
  (`defaults read -g com.apple.universalaccess increaseContrast`) and,
  when on, use the stronger color pair and 1 px borders on surfaces.

## Motion and transparency

Replace slides and springs with a fade when Reduce Motion is on: GPUI
reports it as `cx.reduce_motion()`. Never make people wait for an
animation. Translucent panels (`WindowBackgroundAppearance::Blurred`) get an
opaque background when Reduce Transparency is on
(`defaults read -g com.apple.universalaccess reduceTransparency`).

```rust
let animate = !cx.reduce_motion();
div().when(animate, |this| this.with_animation("appear", Animation::new(Motion::APPEAR.0), |this, t| this.opacity(t)))
```

## Text size

- macOS body text is 13 px and nothing is under 10 px. Use the kit's type
  roles or the theme's font size, not sizes in views.
- Truncated text (`.truncate()`) shows its full value in a tooltip.

macOS has no Dynamic Type, but people must be able to enlarge text to
200%. An app people read in (notes, articles, mail) adds View > Bigger,
Smaller, and Actual Size (`cmd-=`, `cmd--`, `cmd-0`), stores a scale in
prefs, and sizes its reading text from it:

```rust
div().text_size(px(13.) * model.read(cx).prefs.text_scale).child(note.body.clone())
```

To scale the whole UI instead, change `Theme::font_size` from the same
setting.
