# SPDX-FileCopyrightText: 2026 SIDOU contributors
# SPDX-License-Identifier: GPL-3.0-or-later
add_library(sidou_live STATIC
    about.c
    art_pack.c
    asid_out.c
    boot.c
    bootguard.c
    chip_mix.c
    chip_spread.c
    chip_ctl.c
    chip_view.c
    credits.c
    demo_song.c
    font.c
    glow.c
    fx_defaults.c
    fx_live.c
    grid.c
    grid_cold.c
    help_view.c
    learn_view.c
    keys_route.c
    link.c
    lab_draw.c
    lab_edit.c
    lab_song.c
    lab_table.c
    lab_cards.c
    lab_lfo.c
    lab_sound.c
    lab_view.c
    live.c
    live_cutoff.c
    live_setup.c
    live_walk.c
    live_dice.c
    live_freq.c
    live_view.c
    master_gain.c
    logo.c
    logo_bitmap.c
    midi_clock.c
    midi_in.c
    midi_learn.c
    midi_map.c
    midi_out.c
    midi_ring.c
    midi_route.c
    midi_sync.c
    midi_rx.c
    midi_usb.c
    multi.c
    panel.c
    punch_echo.c
    punch_view.c
    reg_ring.c
    scene.c
    scene_art.c
    scene_px.c
    scene_intro.c
    scene_rmr.c
    scene_scope.c
    scene_rmr_motion.c
    scene_song.c
    scene_view.c
    save_key.c
    scope.c
    tail_gate.c
    thump_out.c
    screen.c
    settings.c
    sid_io.c
    sid_view.c
    sine.c
    song_view.c
    song_pages.c
    song_io.c
    song_edit.c
    song_gen.c
    song_ratchet.c
    song_swing.c
    step_clip.c
    step_view.c
    store.c
    sysex.c
    theme.c
    tracker_view.c
    ui_sound.c
    user_profile.c
    user_sound.c
    views.c
    views_devices.c
    views_menu.c
    views_midi.c
    views_popup.c
    views_settings.c
    views_song_menu.c
    views_status.c
    widget.c)
target_include_directories(sidou_live PUBLIC ${CMAKE_CURRENT_SOURCE_DIR})
set_source_files_properties(scene_song.c scene_rmr.c scene_intro.c PROPERTIES COMPILE_OPTIONS "-Os")
set_source_files_properties(lab_sound.c PROPERTIES COMPILE_OPTIONS "-Os")
set_source_files_properties(asid_out.c lab_edit.c user_sound.c lab_table.c ui_sound.c glow.c PROPERTIES COMPILE_OPTIONS "-Oz")
set_source_files_properties(lab_song.c PROPERTIES COMPILE_OPTIONS "-Oz")
set_source_files_properties(link.c PROPERTIES COMPILE_OPTIONS "-Os")
target_link_libraries(sidou_live PUBLIC sidou_core)
target_compile_options(sidou_live PRIVATE -Wall -Wextra -Wshadow)
if(CMAKE_CROSSCOMPILING)
    set_source_files_properties(store.c PROPERTIES COMPILE_OPTIONS -Oz)
    set_source_files_properties(settings.c PROPERTIES COMPILE_OPTIONS -Oz)
    set_source_files_properties(user_profile.c song_io.c sysex.c sid_io.c PROPERTIES COMPILE_OPTIONS -Os)
    set_source_files_properties(midi_route.c multi.c song_view.c PROPERTIES COMPILE_OPTIONS -Os)
    set_source_files_properties(views.c views_menu.c views_settings.c views_status.c chip_view.c learn_view.c tracker_view.c sid_view.c
        PROPERTIES COMPILE_OPTIONS -Os)
    set_source_files_properties(views_popup.c views_song_menu.c views_midi.c views_devices.c
        PROPERTIES COMPILE_OPTIONS -Oz)
    set_source_files_properties(lab_view.c lab_draw.c PROPERTIES COMPILE_OPTIONS -Oz)
    set_source_files_properties(song_pages.c step_view.c song_gen.c PROPERTIES COMPILE_OPTIONS "-Os;-fno-inline-functions;-fno-jump-tables")
    set_source_files_properties(sid_io.c song_io.c sysex.c song_view.c scene_song.c scene_rmr.c scene_intro.c
        midi_learn.c about.c song_edit.c midi_map.c help_view.c logo.c PROPERTIES COMPILE_OPTIONS -Oz)
    set_source_files_properties(keys_route.c panel.c PROPERTIES COMPILE_OPTIONS -Os)
    set_source_files_properties(punch_view.c punch_echo.c PROPERTIES COMPILE_OPTIONS -Oz)
    set_source_files_properties(chip_ctl.c PROPERTIES COMPILE_OPTIONS -Os)
    set_source_files_properties(screen.c PROPERTIES COMPILE_OPTIONS -Oz)
    set_source_files_properties(live_setup.c live_walk.c PROPERTIES COMPILE_OPTIONS -Oz)
    set_source_files_properties(scene.c scene_scope.c PROPERTIES COMPILE_OPTIONS -Os)
    set_source_files_properties(scene_view.c art_pack.c PROPERTIES COMPILE_OPTIONS "-Oz")
    set_source_files_properties(scene_px.c PROPERTIES COMPILE_OPTIONS "-Oz")
    set_source_files_properties(widget.c grid_cold.c PROPERTIES COMPILE_OPTIONS "-Oz")
    set_source_files_properties(midi_out.c PROPERTIES COMPILE_OPTIONS "-Oz")
    set_source_files_properties(song_gen.c song_ratchet.c song_swing.c PROPERTIES COMPILE_OPTIONS "-Oz;-fno-inline-functions;-fno-jump-tables")
    set_source_files_properties(step_view.c step_clip.c PROPERTIES COMPILE_OPTIONS "-Oz;-fno-inline-functions;-fno-jump-tables")
    set_source_files_properties(sid_view.c PROPERTIES COMPILE_OPTIONS "-Oz")
    set_source_files_properties(tracker_view.c PROPERTIES COMPILE_OPTIONS "-Oz")
endif()
