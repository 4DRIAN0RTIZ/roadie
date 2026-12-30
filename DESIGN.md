---
name: Roadie
description: The project board as a touring rig, one rail of hanging passes with one per repo on stage.
colors:
  alu: "#bfc5c8"
  alu-hi: "#dde1e3"
  steel: "#5d666b"
  truss: "#6d767b"
  ink: "#14171a"
  pass: "#fdfdfb"
  case: "#181b1e"
  case-ink: "#eef0f1"
  case-muted: "#b9c0c4"
  case-edge: "#99a2a7"
  case-rule: "#596166"
  orange: "#ee5a2b"
  green: "#14603f"
  tape: "#f2c230"
typography:
  display:
    fontFamily: "Barlow Condensed, Arial Narrow, sans-serif"
    fontSize: "clamp(3.2rem, 7vw, 6rem)"
    fontWeight: 800
    lineHeight: 0.95
  headline:
    fontFamily: "Barlow Condensed, Arial Narrow, sans-serif"
    fontSize: "clamp(2.6rem, 5.5vw, 5rem)"
    fontWeight: 800
    lineHeight: 0.95
  title:
    fontFamily: "Barlow Condensed, Arial Narrow, sans-serif"
    fontSize: "30px"
    fontWeight: 600
    lineHeight: 0.95
  control:
    fontFamily: "Barlow Condensed, Arial Narrow, sans-serif"
    fontSize: "19px"
    fontWeight: 600
    lineHeight: 1
  body:
    fontFamily: "Fragment Mono, ui-monospace, monospace"
    fontSize: "16px"
    fontWeight: 400
    lineHeight: 1.6
    fontFeature: "tnum"
  lede:
    fontFamily: "Fragment Mono, ui-monospace, monospace"
    fontSize: "18px"
    fontWeight: 400
    lineHeight: 1.6
  small:
    fontFamily: "Fragment Mono, ui-monospace, monospace"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.6
  label:
    fontFamily: "Permanent Marker, cursive"
    fontSize: "24px"
    fontWeight: 400
    lineHeight: 1.2
rounded:
  key: "4px"
  control: "5px"
  screen: "6px"
  case: "8px"
  pass: "12px"
spacing:
  gutter: "clamp(18px, 4vw, 56px)"
  stack: "40px"
  column: "36px"
  section: "96px"
components:
  button-primary:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.pass}"
    typography: "{typography.control}"
    rounded: "{rounded.control}"
    padding: "9px 14px"
  button-primary-hover:
    backgroundColor: "{colors.pass}"
    textColor: "{colors.ink}"
  button-copy:
    textColor: "{colors.case-ink}"
    typography: "{typography.small}"
    rounded: "{rounded.key}"
    padding: "5px 10px"
  button-copy-hover:
    backgroundColor: "{colors.tape}"
    textColor: "{colors.ink}"
  kbd:
    backgroundColor: "{colors.pass}"
    textColor: "{colors.ink}"
    rounded: "{rounded.key}"
    padding: "1px 6px"
  tape-label:
    backgroundColor: "{colors.tape}"
    textColor: "{colors.ink}"
    typography: "{typography.label}"
    padding: "6px 16px"
  flight-case:
    backgroundColor: "{colors.case}"
    textColor: "{colors.case-ink}"
    rounded: "{rounded.case}"
    padding: "28px 24px 22px"
  pass-card:
    backgroundColor: "{colors.pass}"
    textColor: "{colors.ink}"
    rounded: "{rounded.pass}"
    padding: "16px 0 12px"
  pass-card-working:
    backgroundColor: "{colors.orange}"
  pass-card-done:
    textColor: "{colors.green}"
---

# Design System: Roadie

## Overview
**Creative North Star: "The Touring Rig"**

The project board is a touring rig: every issue hangs on one rail, and only one per repo is on stage. The page is built from the equipment itself: a brushed-aluminium ground, a steel truss, white laminated passes on lanyard clips, black flight-case panels with metal corners, and gaffer-tape labels written in marker.

It is a light, physical, high-contrast world. It refuses the dark-terminal CLI landing: the terminal appears only as equipment sitting on the aluminium, never as the page ground. A kitchen theme was proposed and rejected by the owner, so no kitchen vocabulary.

**Key Characteristics:**
- Aluminium ground, ink type, black cases for commands, keys and terminal screens.
- State carries the colour: orange is working, green is done.
- Condensed display, monospace body, marker only on tape.
- Depth comes from objects hung or set on the surface, not from floating UI cards.

## Colors
A neutral metal and black field with three loud signal colours, each with one job.

### Primary
- **Safety Orange** (#ee5a2b): the `working` state only: its pass, its station tape, and its full-bleed method row. Text on it is ink.

### Secondary
- **Stage Green** (#14603f): the `done` state only: its station tape (with pass-white text), its pass text, its state word.

### Tertiary
- **Gaffer Yellow** (#f2c230): tape labels, and marks on black cases (prompt sign, repo name, variable names, focus ring), copy-button hover and text selection.

### Neutral
- **Brushed Aluminium** (#bfc5c8): page ground.
- **Polished Aluminium** (#dde1e3): the alternate section band (method).
- **Steel** (#5d666b): hairlines on aluminium, key borders, lanyard slot, scrollbar.
- **Truss Steel** (#6d767b): the truss structure.
- **Ink** (#14171a): text, solid buttons, heavy rules, focus ring on aluminium.
- **Laminate White** (#fdfdfb): passes and keycaps.
- **Case Black** (#181b1e) with **Case White** (#eef0f1): flight cases, terminal screens, the command readout, the pass repo band.
- **Case Grey** (#b9c0c4), **Case Edge** (#99a2a7), **Case Rule** (#596166): secondary text, aluminium extrusion border, and dashed dividers of the cases.

### Named Rules
**The Signal Rule.** Orange means working and green means done. Neither is ever used as decoration, emphasis or a call to action.

## Typography
**Display Font:** Barlow Condensed 600 and 800 (with Arial Narrow, sans-serif)
**Body Font:** Fragment Mono 400 (with ui-monospace, monospace)
**Label Font:** Permanent Marker 400 (with cursive)

All three are self-hosted WOFF2, Latin subset, in `docs/fonts/`. Stencil-tall road-crew headlines, a mono that reads like the terminal tool, and a marker hand reserved for tape.

### Hierarchy
- **Display** (800, clamp(3.2rem, 7vw, 6rem), 0.95, balanced wrap): the hero headline.
- **Headline** (800, clamp(2.6rem, 5.5vw, 5rem), 0.95): section titles.
- **State word** (800, clamp(2.4rem, 4vw, 3.6rem), 1) and **Pass number** (800, 40px, 1): the state name in a method row and the issue number on a pass.
- **Title** (600, 30px): step and sub-section headings. Definition terms use 800 at 28px / 1.05.
- **Control** (600, 19px, 1): solid buttons; nav links use 600 at 20px.
- **Body** (400, 16px, 1.6, tabular figures): prose. Ledes are 18px, capped at 54 to 62ch; step text at 52ch.
- **Small** (400, 13px): notes, copy buttons, terminal screens.
- **Label** (400, 24px, 1.2; 20px / 1.3 on station tape): text written on tape.

### Named Rules
**The Tape Rule.** The marker face appears only on a strip of tape, rotated 1.5 to 2 degrees. It never sets prose, buttons or bare headings.

## Layout
Full-width, with one fluid side inset (`gutter`) instead of a centred container. Sections open with 96px of top padding. The hero is two columns (1.35fr / 1fr, 40px gap): headline left, taped flight case right. The rail below spans five equal stations (gap clamp(8px, 1.6vw, 24px)) pulled up 42px into the truss. The method is a ruled list of rows in four columns (state, title, text, command), not a card grid; its working row bleeds to both edges. Fact trios and the keymap use three columns with a 36px gap.

Breakpoints: at 1000px the hero stacks, method rows go to two columns, facts to one, keymap to two. At 820px the rail turns into one row per station (104px label plus passes), and passes flatten to a single line without clips. At 620px method rows, terminal grids and keymap become one column and the nav takes its own line.

## Elevation & Depth
Physical depth: things that hang or sit on the rig cast a soft, downward, negative-spread shadow. Sections themselves are flat and separated by tone (aluminium to polished aluminium) and rules.

### Shadow Vocabulary
- **Case** (`box-shadow: 0 18px 30px -10px #0008`): flight cases and terminal screens.
- **Pass** (`box-shadow: 0 12px 18px -8px #0007`): hanging passes at rest.
- **Selected pass** (`box-shadow: 0 0 0 3px #14171a, 0 18px 22px -8px #0008`): the pass under control.
- **Truss** (`filter: drop-shadow(0 8px 6px #0004)`): the truss bar.

### Named Rules
**The Hung Object Rule.** A shadow belongs to a physical object (case, screen, pass, truss). Text blocks, rows and sections get none.

## Shapes
Small machined radii that grow with the object: 4px keys and copy buttons, 5px solid buttons, 6px screens, 8px cases, 12px passes. Tape is square-edged and slightly rotated. Flight cases carry a 7px aluminium border, a 1px steel outline and four riveted L-shaped corner plates. Passes have a slot punched at the top and hang from a two-strap lanyard clip. The truss is a triangulated bar between two 6px chords. Rules: 4px ink above the method list, 1px steel between rows, 1px dashed case rule inside cases.

## Components

### Buttons
Solid and mechanical.
- **Primary:** ink fill, laminate text, 2px ink border, condensed 600. Hover inverts. Disabled drops to 40% opacity with a default cursor. Icons are inline 16px SVG strokes.
- **Copy:** transparent with a 1px #7d878c border on a case; hover fills gaffer yellow. Label changes to `copied` or `select manually` for 1.6s.
- **Focus:** 3px outline at 3px offset, ink on aluminium, gaffer yellow inside cases.

### Keycaps
Laminate white, 1px steel border with a 3px bottom edge, 4px radius.

### Tape Labels
Yellow strip with marker text, rotated. Used as the title of a case or a zone; station tape turns orange or green with its state.

### Flight Case
The black panel for anything you type or operate: install commands, keymap, environment variables. Command lines start with a yellow `$` and are separated by dashed rules.

### Navigation
Wordmark `roadie` (800, 34px) left, version beside it in small mono, condensed text links right. Underline on hover.

### Pass (signature)
An issue as a laminate hung on a clip: black repo band, very large issue number, title, state at the foot. Hover shows a steel border; selected (`aria-pressed`) shows a 3px ink ring. A working pass is fully orange and reads `1 per repo`.

### Rail (signature)
Five stations in fixed order (idea, planned, now, working, done) under one truss, each with a taped name and count. A moved pass swings once (0.9s, cubic-bezier(.16,1,.3,1), rotating from the clip); reduced motion removes the swing and smooth scroll. The command that was run is shown in a small case-black readout.

### Terminal Screen
Case-black text redraw of the TUI: 1px grey column boxes, yellow headings, a 3px case-white border on the selected box, labelled as sample data.

## Do's and Don'ts

### Do:
- **Do** keep the page ground aluminium and put terminal content inside a black case or screen.
- **Do** keep orange for working and green for done.
- **Do** show state as a position on the rail or a ruled row, in the order idea, planned, now, working, done.
- **Do** label sample boards and redrawn screens as sample data.

### Don't:
- **Don't** turn the page into a dark-terminal CLI landing.
- **Don't** use kitchen vocabulary or imagery.
- **Don't** set prose or buttons in the marker face.
- **Don't** fabricate screenshots, testimonials or usage numbers.
