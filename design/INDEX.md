# Component index

Generated from `inventory.json` by `tools/build.py`. Do not edit.

143 parts: 19 operation, 38 atom, 15 molecule, 38 organism, 3 group, 17 picture, 13 screen.

Port: `recipe` can be described as data; `code` needs rewriting in each language.

## Operations

| Component | Level | Port | What it is | Source | Flows |
|---|---|---|---|---|---|
| [circle](contracts/operation/circle.json) | operation | recipe | 1 px circle | `draw.rs` `draw_circle` | **unused** |
| [clip-shift](contracts/operation/clip-shift.json) | operation | recipe | clip and move what is drawn | `shift.rs` `Shifted` | all |
| [disc](contracts/operation/disc.json) | operation | recipe | smoothed filled circle | `smooth.rs` `disc` | all |
| [dither](contracts/operation/dither.json) | operation | recipe | two colours mixed on a 4x4 matrix | `draw.rs` `fill_rect_dithered` | **unused** |
| [line](contracts/operation/line.json) | operation | recipe | 1 px line | `draw.rs` `draw_line` | sound, mix |
| [mirror-grid](contracts/operation/mirror-grid.json) | operation | recipe | mirrored 3 px grid for effect pictures | `pixel_grid.rs` `Grid` | mix |
| [outline](contracts/operation/outline.json) | operation | recipe | 1 px rectangle | `draw.rs` `draw_rect` | all |
| [pixel-canvas](contracts/operation/pixel-canvas.json) | operation | code | 160x120 cell canvas for pictures | `pixel.rs` `Canvas` | boot |
| [rect](contracts/operation/rect.json) | operation | recipe | filled rectangle | `draw.rs` `fill_rect` | all |
| [ring](contracts/operation/ring.json) | operation | recipe | ring between two radii | `draw.rs` `fill_annulus` | sequence, sound, arrange, mix |
| [rounded](contracts/operation/rounded.json) | operation | recipe | smoothed rounded rectangle or ring | `smooth.rs` `rounded` | all |
| [shape](contracts/operation/shape.json) | operation | recipe | smoothed shape from an inside test | `smooth.rs` `paint` | sequence, sound, arrange, mix |
| [soft-outline](contracts/operation/soft-outline.json) | operation | recipe | rounded 1 px outline | `draw.rs` `draw_soft_rect` | sequence, sound, mix |
| [soft-rect](contracts/operation/soft-rect.json) | operation | recipe | rounded rectangle at the standard radius | `draw.rs` `fill_soft_rect` | all |
| [sprite-cache](contracts/operation/sprite-cache.json) | operation | code | keeps a costly drawing and copies it back | `sprite.rs` `cached` | sequence, sound, arrange, mix |
| [stroke](contracts/operation/stroke.json) | operation | recipe | line with a width | `draw.rs` `thick_line` | **unused** |
| [text](contracts/operation/text.json) | operation | recipe | 5x7 text | `draw.rs` `draw_text` | all |
| [text-scaled](contracts/operation/text-scaled.json) | operation | recipe | 5x7 text in blocks | `draw.rs` `draw_text_scaled` | all |
| [text-tall](contracts/operation/text-tall.json) | operation | recipe | 6x14 text, the normal readable size | `draw.rs` `draw_text_tall` | all |

## Atoms

| Component | Level | Port | What it is | Source | Flows |
|---|---|---|---|---|---|
| [bar-cell](contracts/atom/bar-cell.json) | atom | recipe | a track's cell in a song bar | `bar_cell.rs` `BarCell` | arrange |
| [chip](contracts/atom/chip.json) | atom | recipe | rounded face with centred name | `chip.rs` `Chip` | all |
| [dim-backdrop](contracts/atom/dim-backdrop.json) | atom | recipe | dithers what is behind a box | `overlay.rs` `dim` | sound, mix, project |
| [dither-fade](contracts/atom/dither-fade.json) | atom | recipe | dithered fade toward one side | `dither_fade.rs` `DitherFade` | all |
| [dot](contracts/atom/dot.json) | atom | recipe | round dot | `dot.rs` `Dot` | all |
| [figure](contracts/atom/figure.json) | atom | recipe | a name on the left and its value on the right | `figure.rs` `Figure` | sound |
| [flash-ring](contracts/atom/flash-ring.json) | atom | recipe | thin ring that flashes round a control and fades | `flash_ring.rs` `FlashRing` | sequence, sound, arrange, mix |
| [focus-ring](contracts/atom/focus-ring.json) | atom | recipe | 2 px ring round the focused cell | `draw.rs` `focus_ring` | sequence, sound, arrange, mix |
| [frame](contracts/atom/frame.json) | atom | recipe | rounded box: ground, ring, shadow | `frame.rs` `Frame` | all |
| [hint-key](contracts/atom/hint-key.json) | atom | recipe | key cap of the hint bar | `hint_key.rs` `HintKey` | all |
| [key-cap](contracts/atom/key-cap.json) | atom | recipe | button name in a raised cap | `status_bar.rs` `key_cap` | all |
| [key-cap-tall](contracts/atom/key-cap-tall.json) | atom | recipe | tall button cap | `status_bar.rs` `tall_key_cap` | boot, project |
| [knob-face](contracts/atom/knob-face.json) | atom | recipe | the round part of a knob: lip, cap, value arc and pointer | `knob_face.rs` `KnobFace` | sequence, sound, arrange, mix |
| [knob-trace](contracts/atom/knob-trace.json) | atom | recipe | recorded motion curve under a knob | `motion_trace.rs` `KnobTrace` | sound |
| [label](contracts/atom/label.json) | atom | recipe | text in a box: small, tall or scaled | `label.rs` `Label` | all |
| [level-meter](contracts/atom/level-meter.json) | atom | recipe | two columns of output lamps | `level_meter.rs` `LevelMeter` | mix |
| [loop-bracket](contracts/atom/loop-bracket.json) | atom | recipe | one end of a loop | `loop_bracket.rs` `LoopBracket` | arrange |
| [marker-line](contracts/atom/marker-line.json) | atom | recipe | a solid mark across a plot | `marker_line.rs` `MarkerLine` | sound, arrange, mix |
| [node-box](contracts/atom/node-box.json) | atom | recipe | box in a signal path: chip, block or titled frame | `node_box.rs` `NodeBox` | mix |
| [note-dash](contracts/atom/note-dash.json) | atom | recipe | a note as a dash, sharp in a track row or rounded in a plot | `note_dash.rs` `NoteDash` | sequence, sound |
| [nudge-mark](contracts/atom/nudge-mark.json) | atom | recipe | how far a note sits past its step | `nudge_mark.rs` `NudgeMark` | sequence |
| [page-dot](contracts/atom/page-dot.json) | atom | recipe | dot on a chip that holds motion | `page_dot.rs` `PageDot` | sound |
| [piano-key](contracts/atom/piano-key.json) | atom | recipe | one key of a roll's keyboard | `piano_key.rs` `PianoKey` | sequence |
| [pitch-cell](contracts/atom/pitch-cell.json) | atom | recipe | one step at one pitch | `pitch_cell.rs` `PitchCell` | sequence, sound |
| [plot-area](contracts/atom/plot-area.json) | atom | recipe | a filled curve under a thick edge | `plot_area.rs` `PlotArea` | **unused** |
| [plot-line](contracts/atom/plot-line.json) | atom | recipe | a line through points, joined or dabbed with stems to a baseline | `plot_line.rs` `PlotLine` | sound, mix |
| [raised-key](contracts/atom/raised-key.json) | atom | recipe | face over a lip | `raised_key.rs` `RaisedKey` | sequence, sound |
| [row-label](contracts/atom/row-label.json) | atom | recipe | name at the left of a row | `row_label.rs` `RowLabel` | sequence |
| [scroll-arrow](contracts/atom/scroll-arrow.json) | atom | recipe | chevron beside a row that scrolls | `scroll_arrow.rs` `ScrollArrow` | sequence, sound |
| [signal-wire](contracts/atom/signal-wire.json) | atom | recipe | dotted wire with a travelling run | `signal_wire.rs` `SignalWire` | mix |
| [step-cell](contracts/atom/step-cell.json) | atom | recipe | one sequencer step: off, on, playing, muted | `step_cell.rs` `StepCell` | sequence, sound |
| [step-dot](contracts/atom/step-dot.json) | atom | recipe | small mark on a step | `step_dot.rs` `StepDot` | all |
| [switch](contracts/atom/switch.json) | atom | recipe | an on/off cell with its word | `switch.rs` `Switch` | mix |
| [tie-bar](contracts/atom/tie-bar.json) | atom | recipe | bar over the cells a held step sounds in | `tie_bar.rs` `TieBar` | sequence |
| [trace-mark](contracts/atom/trace-mark.json) | atom | recipe | motion, record or erase mark | `motion_trace.rs` `TraceMark` | sound |
| [track-bar](contracts/atom/track-bar.json) | atom | recipe | flat track filled to a fraction | `track_bar.rs` `TrackBar` | sound, mix, project, controller |
| [value-bar](contracts/atom/value-bar.json) | atom | recipe | upright bar by value on the foot of its track, solid or in blocks | `value_bar.rs` `ValueBar` | sequence |
| [value-cell](contracts/atom/value-cell.json) | atom | recipe | a step's signed value in a cell, up or down from the middle | `value_cell.rs` `ValueCell` | sound |

## Molecules

| Component | Level | Port | What it is | Source | Flows |
|---|---|---|---|---|---|
| [channel-strip](contracts/molecule/channel-strip.json) | molecule | recipe | mixer channel: pan, fader, mute, solo | `channel_strip.rs` `ChannelStrip` | mix |
| [cloud-readout](contracts/molecule/cloud-readout.json) | molecule | recipe | cloud panel with label and value column | `cloud_readout.rs` `CloudReadout` | sound |
| [envelope-blocks](contracts/molecule/envelope-blocks.json) | molecule | recipe | envelope knobs with the envelope drawn as blocks | `envelope_blocks.rs` `EnvelopeBlocks` | sequence |
| [envelope-curve](contracts/molecule/envelope-curve.json) | molecule | recipe | attack, decay, sustain and release as one line | `envelope.rs` `EnvelopeCurve` | **unused** |
| [grain-switches](contracts/molecule/grain-switches.json) | molecule | recipe | switches stepped by a button each, with key caps | `key_switches.rs` `KeySwitches` | sound |
| [help-tabs](contracts/molecule/help-tabs.json) | molecule | recipe | equal tabs in the help box | `help_tabs.rs` `HelpTabs` | project |
| [knob](contracts/molecule/knob.json) | molecule | recipe | knob with label above, value below and a lit arc | `dial.rs` `RotaryDial` | sequence, sound, arrange, mix |
| [list-row](contracts/molecule/list-row.json) | molecule | recipe | selectable row of a list | `list_row.rs` `ListRow` | sound, project |
| [motion-knob](contracts/molecule/motion-knob.json) | molecule | recipe | knob with its trace and mark | `motion_knob.rs` `MotionKnob` | sound |
| [popover](contracts/molecule/popover.json) | molecule | recipe | one large value over the screen | `popover.rs` `Popover` | controller |
| [song-bar](contracts/molecule/song-bar.json) | molecule | recipe | one bar of the song: head and ten track cells | `song_bar.rs` `SongBar` | arrange |
| [song-overview](contracts/molecule/song-overview.json) | molecule | recipe | whole-song strip with the visible window | `song_overview.rs` `SongOverview` | arrange |
| [synth-readout](contracts/molecule/synth-readout.json) | molecule | recipe | label and value column beside the note line, over its scope | `synth_readout.rs` `SynthReadout` | sound |
| [synth-scope](contracts/molecule/synth-scope.json) | molecule | recipe | line plot of a waveform or curve in a frame | `synth_scope.rs` `SynthScope` | sound |
| [tab-row](contracts/molecule/tab-row.json) | molecule | recipe | row of tabs over a knob group | `tab_row.rs` `TabRow` | sequence, arrange, mix |

## Organisms

| Component | Level | Port | What it is | Source | Flows |
|---|---|---|---|---|---|
| [arp-page](contracts/organism/arp-page.json) | organism | recipe | panel around the arp bar | `arp_page.rs` `ArpPage` | sound |
| [compressor-page](contracts/organism/compressor-page.json) | organism | recipe | curve, state line and knobs | `compressor_page.rs` `CompressorPage` | mix |
| [controller-overlay](contracts/organism/controller-overlay.json) | organism | recipe | controller strip, legend and tempo popover | `controller_overlay.rs` `ControllerOverlay` | controller |
| [curve-lane](contracts/organism/curve-lane.json) | organism | recipe | one knob's offsets as a curve over the step columns | `motion_trace.rs` `CurveLane` | sound |
| [drum-knobs](contracts/organism/drum-knobs.json) | organism | recipe | 3x2 knob block | `knob_blocks.rs` `DrumKnobs` | sound |
| [drum-row](contracts/organism/drum-row.json) | organism | recipe | eight drums to choose from | `drum_row.rs` `DrumRow` | sound |
| [filter-popup](contracts/organism/filter-popup.json) | organism | recipe | track chips, response and knobs in a dialog | `filter_popup.rs` `FilterPopup` | **unused** |
| [flow-map](contracts/organism/flow-map.json) | organism | recipe | signal path in blocks | `flow_map.rs` `FlowMap` | mix |
| [grain-deck](contracts/organism/grain-deck.json) | organism | recipe | knob page with voice and page chips | `grain_deck.rs` `GrainDeck` | sound |
| [header](contracts/organism/header.json) | organism | recipe | screen tabs, path and badges | `nav_bar.rs` `NavBar` | all |
| [header-content](contracts/organism/header-content.json) | organism | recipe | what the header shows on each screen | `header_content.rs` `HeaderContent` | all |
| [help-popup](contracts/organism/help-popup.json) | organism | recipe | controls list and settings | `help_popup.rs` `HelpPopup` | project |
| [hint-bar](contracts/organism/hint-bar.json) | organism | recipe | button hints, turning through pages | `status_bar.rs` `HintBar` | all |
| [list-picker](contracts/organism/list-picker.json) | organism | recipe | scrolling list with a tag | `list_picker.rs` `ListPicker` | sound, project |
| [mod-grid](contracts/organism/mod-grid.json) | organism | recipe | rows of signed values, one cell a step | `mod_grid.rs` `ModGrid` | sound |
| [motion-lane](contracts/organism/motion-lane.json) | organism | recipe | recorded motion of the focused knob, with its erase tip | `motion_lane.rs` `MotionLane` | sound |
| [note-bar](contracts/organism/note-bar.json) | organism | recipe | a bar of notes against its beats, with the held notes and their levels | `note_bar.rs` `NoteBar` | sound |
| [note-rows](contracts/organism/note-rows.json) | organism | recipe | piano roll notes shown inside a track row | `note_rows.rs` `NoteRows` | sequence |
| [pad-legend](contracts/organism/pad-legend.json) | organism | recipe | 4x4 legend of the pads | `surface_strip.rs` `PadLegend` | controller |
| [pattern-knobs](contracts/organism/pattern-knobs.json) | organism | recipe | a row of knobs that scrolls with the focus | `pattern_knobs.rs` `PatternKnobs` | sequence |
| [piano-roll](contracts/organism/piano-roll.json) | organism | recipe | keys, note grid, velocities | `piano_roll.rs` `PianoRoll` | sequence |
| [preset-picker](contracts/organism/preset-picker.json) | organism | recipe | song preset list in a dialog | `list_dialog.rs` `ListDialog` | project |
| [response-plot](contracts/organism/response-plot.json) | organism | recipe | filter response with cutoff | `response_plot.rs` `ResponsePlot` | **unused** |
| [routing-grid](contracts/organism/routing-grid.json) | organism | recipe | channel by destination cells | `routing_grid.rs` `RoutingGrid` | mix |
| [sample-files](contracts/organism/sample-files.json) | organism | recipe | file list and message box | `file_list.rs` `FileList` | sound |
| [sample-picker](contracts/organism/sample-picker.json) | organism | recipe | sound chips and file list in a dialog | `sample_dialog.rs` `SampleDialog` | sound |
| [sample-slots](contracts/organism/sample-slots.json) | organism | recipe | the sounds and what each uses | `slot_list.rs` `SlotList` | sound |
| [song-knobs](contracts/organism/song-knobs.json) | organism | recipe | five song knobs | `knob_blocks.rs` `SongKnobs` | arrange |
| [song-timeline](contracts/organism/song-timeline.json) | organism | recipe | scrolling bars, loop marks and playhead | `song_timeline.rs` `SongTimeline` | arrange |
| [sound-picker](contracts/organism/sound-picker.json) | organism | recipe | synth sound list in a dialog | `list_dialog.rs` `ListDialog` | sound |
| [step-marks](contracts/organism/step-marks.json) | organism | recipe | note, velocity and chance marks on steps | `step_marks.rs` `StepMarks` | sequence |
| [step-matrix](contracts/organism/step-matrix.json) | organism | recipe | tracks by steps grid with cursor and playhead | `matrix.rs` `StepMatrix` | sequence |
| [surface-strip](contracts/organism/surface-strip.json) | organism | recipe | controller state in place of the hint bar | `surface_strip.rs` `SurfaceStrip` | controller |
| [synth-deck](contracts/organism/synth-deck.json) | organism | recipe | knob page with page chips | `synth_deck.rs` `SynthDeck` | sound |
| [synth-notes](contracts/organism/synth-notes.json) | organism | recipe | 16-step note line | `synth_notes.rs` `SynthNotes` | sound |
| [synth-roll-line](contracts/organism/synth-roll-line.json) | organism | recipe | note line for a piano roll track | `synth_roll_line.rs` `SynthRollLine` | sound |
| [theme-settings](contracts/organism/theme-settings.json) | organism | recipe | list under a heading | `titled_list.rs` `TitledList` | project |
| [transfer-plot](contracts/organism/transfer-plot.json) | organism | recipe | compressor curve and reduction meter | `transfer.rs` `TransferPlot` | mix |

## Groups

| Component | Level | Port | What it is | Source | Flows |
|---|---|---|---|---|---|
| [card](contracts/group/card.json) | group | recipe | frame with no label, content slot | `panel.rs` `card` | sound, mix |
| [modal](contracts/group/modal.json) | group | recipe | dialog frame: title, content slot, dimmed screen behind | `overlay.rs` `Modal` | sound, project |
| [panel](contracts/group/panel.json) | group | recipe | frame with a label top left and a content slot; active or not | `panel.rs` `Panel` | sequence, sound |

## Pictures

| Component | Level | Port | What it is | Source | Flows |
|---|---|---|---|---|---|
| [boot-effects](contracts/picture/boot-effects.json) | picture | recipe | title lettering, bolt, sparks | `boot_fx.rs` `slam_title` | boot |
| [boot-phrase](contracts/picture/boot-phrase.json) | picture | recipe | phrase and stamp under the title | `boot_phrase.rs` `draw` | boot |
| [boot-scene](contracts/picture/boot-scene.json) | picture | recipe | sky, sun, mountains and floor | `boot_scene.rs` `sky` | boot |
| [boot-screen](contracts/picture/boot-screen.json) | picture | recipe | animated title screen | `boot.rs` `BootScreen` | boot |
| [cloud-hits](contracts/picture/cloud-hits.json) | picture | recipe | swell and flash from triggers | `cloud_hits.rs` `Hits` | sound |
| [cloud-view](contracts/picture/cloud-view.json) | picture | recipe | turnable projection for the cloud | `cloud_view.rs` `Projection` | sound |
| [drum-metals](contracts/picture/drum-metals.json) | picture | recipe | hats, cowbell, clap | `drum_things.rs` `hats` | sound |
| [drum-miniatures](contracts/picture/drum-miniatures.json) | picture | recipe | eight character-cell sprites | `drum_sprites.rs` `sprite` | sound |
| [drum-pen](contracts/picture/drum-pen.json) | picture | recipe | polygon drawing on a 3 px grid | `drum_pen.rs` `Pen` | sound |
| [drum-picture](contracts/picture/drum-picture.json) | picture | recipe | drum that reacts to its knobs | `drum_icon.rs` `DrumIcon` | sound |
| [drum-skins](contracts/picture/drum-skins.json) | picture | recipe | kick, snare, rim, tom | `drum_shells.rs` `kick` | sound |
| [dual-stream](contracts/picture/dual-stream.json) | picture | recipe | dual delay, both ways from the middle | `dual_stream.rs` `DualStream` | mix |
| [grain-trail](contracts/picture/grain-trail.json) | picture | recipe | recent grains in the stereo field | `grain_trail.rs` `GrainTrail` | sound |
| [ping-hops](contracts/picture/ping-hops.json) | picture | recipe | ping-pong hops | `ping_hops.rs` `PingHops` | mix |
| [pixel-cloud](contracts/picture/pixel-cloud.json) | picture | recipe | grain source clouds | `pixel_cloud.rs` `PixelCloud` | sound |
| [reverb-ridges](contracts/picture/reverb-ridges.json) | picture | recipe | reverb tail as ridges | `tail_ridges.rs` `TailRidges` | mix |
| [tape-deck](contracts/picture/tape-deck.json) | picture | recipe | tape delay reels and echoes | `tape_deck.rs` `TapeDeck` | mix |

## Screens

| Component | Level | Port | What it is | Source | Flows |
|---|---|---|---|---|---|
| [screen-arranger](contracts/screen/screen-arranger.json) | screen | recipe | ARRANGER screen | `screen_arranger.rs` `ScreenArranger` | arrange |
| [screen-dialogs](contracts/screen/screen-dialogs.json) | screen | recipe | the open dialog over a screen | `screen_dialogs.rs` `ScreenDialogs` | sound, project |
| [screen-drums](contracts/screen/screen-drums.json) | screen | recipe | DRUMS screen | `screen_drums.rs` `ScreenDrums` | sound |
| [screen-effects](contracts/screen/screen-effects.json) | screen | recipe | EFFECTS screen, two pages or both rows of knobs | `screen_effects.rs` `ScreenEffects` | mix |
| [screen-flow](contracts/screen/screen-flow.json) | screen | recipe | FLOW screen | `screen_flow.rs` `ScreenFlow` | mix |
| [screen-granular](contracts/screen/screen-granular.json) | screen | recipe | GRANULAR screen | `screen_granular.rs` `ScreenGranular` | sound |
| [screen-help](contracts/screen/screen-help.json) | screen | recipe | the help dialog with this app's controls | `screen_help.rs` `ScreenHelp` | project |
| [screen-mixer](contracts/screen/screen-mixer.json) | screen | recipe | MIXER screen: ten channel strips | `screen_mixer.rs` `ScreenMixer` | mix |
| [screen-pattern](contracts/screen/screen-pattern.json) | screen | recipe | PATTERN screen | `screen_pattern.rs` `ScreenPattern` | sequence |
| [screen-piano-roll](contracts/screen/screen-piano-roll.json) | screen | recipe | piano roll screen | `screen_piano_roll.rs` `ScreenPianoRoll` | sequence |
| [screen-router](contracts/screen/screen-router.json) | screen | recipe | ROUTER screen, two pages | `screen_router.rs` `ScreenRouter` | mix |
| [screen-samples](contracts/screen/screen-samples.json) | screen | recipe | SAMPLES screen | `screen_samples.rs` `ScreenSamples` | sound |
| [screen-synths](contracts/screen/screen-synths.json) | screen | recipe | SYNTHS screen | `screen_synths.rs` `ScreenSynths` | sound |

## Built more than once

Parts that do the same job in separate code: merge candidates.

| Job | Copies |
|---|---|
| key cap | key-cap (`status_bar.rs`), key-cap-tall (`status_bar.rs`) |
| selector chip | chip (`chip.rs`), tab-row (`tab_row.rs`), help-tabs (`help_tabs.rs`), filter-popup (`filter_popup.rs`) |
| readout column | synth-readout (`synth_readout.rs`), cloud-readout (`cloud_readout.rs`) |
| list | list-picker (`list_picker.rs`), sample-slots (`slot_list.rs`), sample-files (`file_list.rs`) |
| scrolling knob row | pattern-knobs (`pattern_knobs.rs`), synth-deck (`synth_deck.rs`) |
| synth line | synth-notes (`synth_notes.rs`), synth-roll-line (`synth_roll_line.rs`) |

## Groups and what is in their slots

| Group | Label | In | Holds | Inside |
|---|---|---|---|---|
| panel | &lt;synth> LINE // PAT &lt;n> | screen-synths | synth-notes, synth-roll-line, mod-grid, motion-lane, synth-readout |  |
| panel | GRAIN SOURCE CLOUD // &lt;track> | cloud-readout | pixel-cloud, figure |  |
| panel | GRAINS // L-R | cloud-readout | grain-trail | GRAIN SOURCE CLOUD // &lt;track> |
| panel | PIANO ROLL // &lt;track> // PAT &lt;n> | screen-piano-roll | piano-roll |  |
| card | (effect picture) | screen-effects | tape-deck, dual-stream, ping-hops, reverb-ridges |  |
