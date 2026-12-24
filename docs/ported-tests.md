# Ported tests of fast_qr v0.15.0

The published fast_qr 0.15.0 crate has commit c586d9193a7fa80410fe6e0509f9770709e8aeec as its
`vcs_info` commit (no `v0.15.0` tag exists in the repository today). It has 222 active tests under
`src/tests/` and no `tests/` directory. Every active test is listed below with its port in this
repository and the origin comment in that file. Each port keeps the test name, inputs and expected
values copied from the Rust source; only the Rust API spellings (QRBuilder, QRCode::new, builder
structs) are translated to this library's `Options`/`encode`/`SvgOptions`/`ImageBuilder` equivalents.

## Rust tests

| Original file | Test | Port / status |
|---|---|---|
| `src/tests/builder.rs` | `forced_numeric_mode_with_letters_is_an_error` | ported: `bqr/ported/builder_tests.blood` (`forced_numeric_mode_with_letters_is_an_error`) |
| `src/tests/builder.rs` | `forced_alphanumeric_mode_with_lowercase_is_an_error` | ported: `bqr/ported/builder_tests.blood` (`forced_alphanumeric_mode_with_lowercase_is_an_error`) |
| `src/tests/builder.rs` | `forced_mode_that_fits_still_works` | ported: `bqr/ported/builder_tests.blood` (`forced_mode_that_fits_still_works`) |
| `src/tests/builder.rs` | `qrcode_error_messages` | ported: `bqr/ported/builder_tests.blood` (`qrcode_error_messages`) |
| `src/tests/builder.rs` | `ecl_used_by_default_is_quartile` | ported: `bqr/ported/builder_tests.blood` (`ecl_used_by_default_is_quartile`) |
| `src/tests/bytes.rs` | `it_can_fit_an_image` | Not applicable: compares exact PNG bytes written by resvg via ImageBuilder::to_bytes; resvg and that byte stream are not in bqr.image (our PNG encoder has golden PNG tests) |
| `src/tests/bytes.rs` | `image_with_ampersand_in_href_renders` | ported: `image/ported/bytes_tests.blood` (`image_with_ampersand_in_href_renders`) |
| `src/tests/bytes.rs` | `image_zero_size_is_an_error` | ported: `image/ported/bytes_tests.blood` (`image_zero_size_is_an_error`) |
| `src/tests/colors.rs` | `parse_hex_color_accepts_valid_colors` | ported: `bqr/ported/colors_tests.blood` (`parse_hex_color_accepts_valid_colors`) |
| `src/tests/colors.rs` | `parse_hex_color_rejects_invalid_colors` | ported: `bqr/ported/colors_tests.blood` (`parse_hex_color_rejects_invalid_colors`) |
| `src/tests/compact.rs` | `push8_lined` | ported: `bqr/ported/compact_tests.blood` (`push8_lined`) |
| `src/tests/compact.rs` | `push_bits_half` | ported: `bqr/ported/compact_tests.blood` (`push_bits_half`) |
| `src/tests/compact.rs` | `push_bits_random` | ported: `bqr/ported/compact_tests.blood` (`push_bits_random`) |
| `src/tests/compact.rs` | `push_bits_push8` | ported: `bqr/ported/compact_tests.blood` (`push_bits_push8`) |
| `src/tests/compact.rs` | `push_bits_push8_2` | ported: `bqr/ported/compact_tests.blood` (`push_bits_push8_2`) |
| `src/tests/compact.rs` | `push8_push_bits` | ported: `bqr/ported/compact_tests.blood` (`push8_push_bits`) |
| `src/tests/compact.rs` | `push_slice` | ported: `bqr/ported/compact_tests.blood` (`push_slice`) |
| `src/tests/compact.rs` | `push_slice_off` | ported: `bqr/ported/compact_tests.blood` (`push_slice_off`) |
| `src/tests/compact.rs` | `push_bitfs_off` | ported: `bqr/ported/compact_tests.blood` (`push_bitfs_off`) |
| `src/tests/compact.rs` | `push_random` | ported: `bqr/ported/compact_tests.blood` (`push_random`) |
| `src/tests/compact.rs` | `compact_display_prints_all_bits` | Not applicable: CompactQR and its Display do not exist in our API (BitWriter has no Display) |
| `src/tests/datamasking.rs` | `mask_checkerboard_test` | ported: `bqr/ported/datamasking_tests.blood` (`mask_checkerboard_test`) |
| `src/tests/datamasking.rs` | `mask_horizontal_test` | ported: `bqr/ported/datamasking_tests.blood` (`mask_horizontal_test`) |
| `src/tests/datamasking.rs` | `mask_vertical_test` | ported: `bqr/ported/datamasking_tests.blood` (`mask_vertical_test`) |
| `src/tests/datamasking.rs` | `mask_diagonal_test` | ported: `bqr/ported/datamasking_tests.blood` (`mask_diagonal_test`) |
| `src/tests/datamasking.rs` | `mask_large_checkerboard_test` | ported: `bqr/ported/datamasking_tests.blood` (`mask_large_checkerboard_test`) |
| `src/tests/datamasking.rs` | `mask_field_test` | ported: `bqr/ported/datamasking_tests.blood` (`mask_field_test`) |
| `src/tests/datamasking.rs` | `mask_diamond_test` | ported: `bqr/ported/datamasking_tests.blood` (`mask_diamond_test`) |
| `src/tests/datamasking.rs` | `mask_meadow_test` | ported: `bqr/ported/datamasking_tests.blood` (`mask_meadow_test`) |
| `src/tests/default.rs` | `from_bool_v1` | ported: `bqr/ported/default_tests.blood` (`from_bool_v1`) |
| `src/tests/default.rs` | `from_bool_v3` | ported: `bqr/ported/default_tests.blood` (`from_bool_v3`) |
| `src/tests/default.rs` | `from_bool_v7` | ported: `bqr/ported/default_tests.blood` (`from_bool_v7`) |
| `src/tests/encode.rs` | `best_encoding_numeric_0` | ported: `bqr/ported/encode_tests.blood` (`best_encoding_numeric_0`) |
| `src/tests/encode.rs` | `best_encoding_numeric_1` | ported: `bqr/ported/encode_tests.blood` (`best_encoding_numeric_1`) |
| `src/tests/encode.rs` | `best_encoding_alnum_0` | ported: `bqr/ported/encode_tests.blood` (`best_encoding_alnum_0`) |
| `src/tests/encode.rs` | `best_encoding_alnum_1` | ported: `bqr/ported/encode_tests.blood` (`best_encoding_alnum_1`) |
| `src/tests/encode.rs` | `best_encoding_byte_0` | ported: `bqr/ported/encode_tests.blood` (`best_encoding_byte_0`) |
| `src/tests/encode.rs` | `best_encoding_byte_1` | ported: `bqr/ported/encode_tests.blood` (`best_encoding_byte_1`) |
| `src/tests/encode.rs` | `best_encoding_byte_2` | ported: `bqr/ported/encode_tests.blood` (`best_encoding_byte_2`) |
| `src/tests/encode.rs` | `encode_byte_1` | ported: `bqr/ported/encode_tests.blood` (`encode_byte_1`) |
| `src/tests/encode.rs` | `encode_alphanumeric_1` | ported: `bqr/ported/encode_tests.blood` (`encode_alphanumeric_1`) |
| `src/tests/encode.rs` | `encode_numeric_1` | ported: `bqr/ported/encode_tests.blood` (`encode_numeric_1`) |
| `src/tests/encode.rs` | `encode_numeric_2` | ported: `bqr/ported/encode_tests.blood` (`encode_numeric_2`) |
| `src/tests/encode.rs` | `encode_numeric_3` | ported: `bqr/ported/encode_tests.blood` (`encode_numeric_3`) |
| `src/tests/encode.rs` | `encode_numeric_4` | ported: `bqr/ported/encode_tests.blood` (`encode_numeric_4`) |
| `src/tests/error_correction.rs` | `error_code_computation_01` | ported: `bqr/ported/error_correction_tests.blood` (`error_code_computation_01`) |
| `src/tests/error_correction.rs` | `error_code_computation_02` | ported: `bqr/ported/error_correction_tests.blood` (`error_code_computation_02`) |
| `src/tests/error_correction.rs` | `error_code_computation_03` | ported: `bqr/ported/error_correction_tests.blood` (`error_code_computation_03`) |
| `src/tests/error_correction.rs` | `error_code_computation_04` | ported: `bqr/ported/error_correction_tests.blood` (`error_code_computation_04`) |
| `src/tests/error_correction.rs` | `error_code_computation_821043386` | ported: `bqr/ported/error_correction_tests.blood` (`error_code_computation_821043386`) |
| `src/tests/error_correction.rs` | `error_code_computation_struct_31_0` | ported: `bqr/ported/error_correction_tests.blood` (`error_code_computation_struct_31_0`) |
| `src/tests/error_correction.rs` | `error_code_computation_struct_31_1` | ported: `bqr/ported/error_correction_tests.blood` (`error_code_computation_struct_31_1`) |
| `src/tests/error_correction.rs` | `division_small_1` | ported: `bqr/ported/error_correction_tests.blood` (`division_small_1`) |
| `src/tests/polynomials.rs` | `generator_polynomials` | ported: `bqr/ported/polynomials_tests.blood` (`generator_polynomials`) |
| `src/tests/polynomials.rs` | `generator1` | ported: `bqr/ported/polynomials_tests.blood` (`generator1`) |
| `src/tests/polynomials.rs` | `generator2` | ported: `bqr/ported/polynomials_tests.blood` (`generator2`) |
| `src/tests/polynomials.rs` | `generator3` | ported: `bqr/ported/polynomials_tests.blood` (`generator3`) |
| `src/tests/polynomials.rs` | `generator4` | ported: `bqr/ported/polynomials_tests.blood` (`generator4`) |
| `src/tests/polynomials.rs` | `generator5` | ported: `bqr/ported/polynomials_tests.blood` (`generator5`) |
| `src/tests/polynomials.rs` | `generator6` | ported: `bqr/ported/polynomials_tests.blood` (`generator6`) |
| `src/tests/polynomials.rs` | `generator7` | ported: `bqr/ported/polynomials_tests.blood` (`generator7`) |
| `src/tests/polynomials.rs` | `generator8` | ported: `bqr/ported/polynomials_tests.blood` (`generator8`) |
| `src/tests/polynomials.rs` | `generator9` | ported: `bqr/ported/polynomials_tests.blood` (`generator9`) |
| `src/tests/polynomials.rs` | `generator10` | ported: `bqr/ported/polynomials_tests.blood` (`generator10`) |
| `src/tests/polynomials.rs` | `generator11` | ported: `bqr/ported/polynomials_tests.blood` (`generator11`) |
| `src/tests/polynomials.rs` | `generator12` | ported: `bqr/ported/polynomials_tests.blood` (`generator12`) |
| `src/tests/polynomials.rs` | `generator13` | ported: `bqr/ported/polynomials_tests.blood` (`generator13`) |
| `src/tests/polynomials.rs` | `generator14` | ported: `bqr/ported/polynomials_tests.blood` (`generator14`) |
| `src/tests/polynomials.rs` | `generator15` | ported: `bqr/ported/polynomials_tests.blood` (`generator15`) |
| `src/tests/polynomials.rs` | `generator16` | ported: `bqr/ported/polynomials_tests.blood` (`generator16`) |
| `src/tests/polynomials.rs` | `generator17` | ported: `bqr/ported/polynomials_tests.blood` (`generator17`) |
| `src/tests/polynomials.rs` | `generator18` | ported: `bqr/ported/polynomials_tests.blood` (`generator18`) |
| `src/tests/polynomials.rs` | `generator19` | ported: `bqr/ported/polynomials_tests.blood` (`generator19`) |
| `src/tests/polynomials.rs` | `generator20` | ported: `bqr/ported/polynomials_tests.blood` (`generator20`) |
| `src/tests/polynomials.rs` | `generator21` | ported: `bqr/ported/polynomials_tests.blood` (`generator21`) |
| `src/tests/polynomials.rs` | `generator22` | ported: `bqr/ported/polynomials_tests.blood` (`generator22`) |
| `src/tests/polynomials.rs` | `generator23` | ported: `bqr/ported/polynomials_tests.blood` (`generator23`) |
| `src/tests/polynomials.rs` | `generator24` | ported: `bqr/ported/polynomials_tests.blood` (`generator24`) |
| `src/tests/polynomials.rs` | `generator25` | ported: `bqr/ported/polynomials_tests.blood` (`generator25`) |
| `src/tests/polynomials.rs` | `generator26` | ported: `bqr/ported/polynomials_tests.blood` (`generator26`) |
| `src/tests/polynomials.rs` | `generator27` | ported: `bqr/ported/polynomials_tests.blood` (`generator27`) |
| `src/tests/polynomials.rs` | `generator28` | ported: `bqr/ported/polynomials_tests.blood` (`generator28`) |
| `src/tests/polynomials.rs` | `generator29` | ported: `bqr/ported/polynomials_tests.blood` (`generator29`) |
| `src/tests/polynomials.rs` | `generator30` | ported: `bqr/ported/polynomials_tests.blood` (`generator30`) |
| `src/tests/polynomials.rs` | `generator31` | ported: `bqr/ported/polynomials_tests.blood` (`generator31`) |
| `src/tests/polynomials.rs` | `generator32` | ported: `bqr/ported/polynomials_tests.blood` (`generator32`) |
| `src/tests/polynomials.rs` | `generator33` | ported: `bqr/ported/polynomials_tests.blood` (`generator33`) |
| `src/tests/polynomials.rs` | `generator34` | ported: `bqr/ported/polynomials_tests.blood` (`generator34`) |
| `src/tests/polynomials.rs` | `generator35` | ported: `bqr/ported/polynomials_tests.blood` (`generator35`) |
| `src/tests/polynomials.rs` | `generator36` | ported: `bqr/ported/polynomials_tests.blood` (`generator36`) |
| `src/tests/polynomials.rs` | `generator37` | ported: `bqr/ported/polynomials_tests.blood` (`generator37`) |
| `src/tests/polynomials.rs` | `generator38` | ported: `bqr/ported/polynomials_tests.blood` (`generator38`) |
| `src/tests/polynomials.rs` | `generator39` | ported: `bqr/ported/polynomials_tests.blood` (`generator39`) |
| `src/tests/polynomials.rs` | `generator40` | ported: `bqr/ported/polynomials_tests.blood` (`generator40`) |
| `src/tests/ported.rs` | `qrcode_annex_i_forced_mask` | ported: `bqr/ported/ported_tests.blood` (`qrcode_annex_i_forced_mask`) |
| `src/tests/ported.rs` | `qrcode_poly_mod_1` | ported: `bqr/ported/ported_tests.blood` (`qrcode_poly_mod_1`) |
| `src/tests/ported.rs` | `qrcode_poly_mod_2` | ported: `bqr/ported/ported_tests.blood` (`qrcode_poly_mod_2`) |
| `src/tests/ported.rs` | `qrcode_poly_mod_3` | ported: `bqr/ported/ported_tests.blood` (`qrcode_poly_mod_3`) |
| `src/tests/ported.rs` | `qrcode_iso_18004_2006_numeric_example_1` | ported: `bqr/ported/ported_tests.blood` (`qrcode_iso_18004_2006_numeric_example_1`) |
| `src/tests/ported.rs` | `qrcode_iso_18004_2000_numeric_example_2` | ported: `bqr/ported/ported_tests.blood` (`qrcode_iso_18004_2000_numeric_example_2`) |
| `src/tests/ported.rs` | `qrcode_iso_18004_2006_alphanumeric_example` | ported: `bqr/ported/ported_tests.blood` (`qrcode_iso_18004_2006_alphanumeric_example`) |
| `src/tests/ported.rs` | `qrcode_finish_hello_world` | ported: `bqr/ported/ported_tests.blood` (`qrcode_finish_hello_world`) |
| `src/tests/ported.rs` | `qrcode_all_functional_patterns_v2` | ported: `bqr/ported/ported_tests.blood` (`qrcode_all_functional_patterns_v2`) |
| `src/tests/ported.rs` | `qrcode_alignment_patterns_v3` | ported: `bqr/ported/ported_tests.blood` (`qrcode_alignment_patterns_v3`) |
| `src/tests/ported.rs` | `qrcode_alignment_patterns_v7` | ported: `bqr/ported/ported_tests.blood` (`qrcode_alignment_patterns_v7`) |
| `src/tests/ported.rs` | `qrcode_timing_patterns_v1` | ported: `bqr/ported/ported_tests.blood` (`qrcode_timing_patterns_v1`) |
| `src/tests/ported.rs` | `qrcode_version_info_v7` | ported: `bqr/ported/ported_tests.blood` (`qrcode_version_info_v7`) |
| `src/tests/ported.rs` | `qrcode_reserved_format_info_v1` | ported: `bqr/ported/ported_tests.blood` (`qrcode_reserved_format_info_v1`) |
| `src/tests/ported.rs` | `qrcode_format_info_l_large_checkerboard` | ported: `bqr/ported/ported_tests.blood` (`qrcode_format_info_l_large_checkerboard`) |
| `src/tests/ported.rs` | `qrcode_apply_mask_checkerboard_v1` | ported: `bqr/ported/ported_tests.blood` (`qrcode_apply_mask_checkerboard_v1`) |
| `src/tests/ported.rs` | `qrcode_draw_data_v2` | ported: `bqr/ported/ported_tests.blood` (`qrcode_draw_data_v2`) |
| `src/tests/ported.rs` | `qrcode_data_module_order_v1` | ported: `bqr/ported/ported_tests.blood` (`qrcode_data_module_order_v1`) |
| `src/tests/ported.rs` | `qr_code_with_version_v1_h` | ported: `bqr/ported/ported_tests.blood` (`qr_code_with_version_v1_h`) |
| `src/tests/ported.rs` | `qr_code_very_large_input_is_rejected` | ported: `bqr/ported/ported_tests.blood` (`qr_code_very_large_input_is_rejected`) |
| `src/tests/ported.rs` | `qr_code_empty_input` | ported: `bqr/ported/ported_tests.blood` (`qr_code_empty_input`) |
| `src/tests/roundtrip.rs` | `roundtrip_every_version_ecl_mode_and_mask` | ported: `bqr/ported/roundtrip_tests.blood` (`roundtrip_every_version_ecl_mode_and_mask`) |
| `src/tests/roundtrip.rs` | `roundtrip_every_mask_small_versions` | ported: `bqr/ported/roundtrip_tests.blood` (`roundtrip_every_mask_small_versions`) |
| `src/tests/roundtrip.rs` | `roundtrip_automatic_parameters` | ported: `bqr/ported/roundtrip_tests.blood` (`roundtrip_automatic_parameters`) |
| `src/tests/roundtrip.rs` | `reader_detects_corruption` | ported: `bqr/ported/roundtrip_tests.blood` (`reader_detects_corruption`) |
| `src/tests/score.rs` | `example_com` | ported: `bqr/ported/score_tests.blood` (`example_com`) |
| `src/tests/score.rs` | `fast_qr_com` | ported: `bqr/ported/score_tests.blood` (`fast_qr_com`) |
| `src/tests/score.rs` | `xiaojiba_dev` | ported: `bqr/ported/score_tests.blood` (`xiaojiba_dev`) |
| `src/tests/score.rs` | `adjacent_line` | ported: `bqr/ported/score_tests.blood` (`adjacent_line`) |
| `src/tests/score.rs` | `line_by_line_xiaojiba` | ported: `bqr/ported/score_tests.blood` (`line_by_line_xiaojiba`) |
| `src/tests/score.rs` | `col_by_col_xiaojiba` | ported: `bqr/ported/score_tests.blood` (`col_by_col_xiaojiba`) |
| `src/tests/score.rs` | `pattern` | ported: `bqr/ported/score_tests.blood` (`pattern`) |
| `src/tests/score.rs` | `mask_selection_considers_columns` | ported: `bqr/ported/score_tests.blood` (`mask_selection_considers_columns`) |
| `src/tests/score.rs` | `adjacent_runs_include_function_modules` | ported: `bqr/ported/score_tests.blood` (`adjacent_runs_include_function_modules`) |
| `src/tests/score.rs` | `blocks_include_function_modules` | ported: `bqr/ported/score_tests.blood` (`blocks_include_function_modules`) |
| `src/tests/score.rs` | `automatic_mask_minimizes_penalty_of_final_symbol` | ported: `bqr/ported/score_tests.blood` (`automatic_mask_minimizes_penalty_of_final_symbol`) |
| `src/tests/structure.rs` | `structure_codewords_data` | ported: `bqr/ported/structure_tests.blood` (`structure_codewords_data`) |
| `src/tests/structure.rs` | `structure_codewords_error` | ported: `bqr/ported/structure_tests.blood` (`structure_codewords_error`) |
| `src/tests/structure.rs` | `structure_codewords_binary_repr` | ported: `bqr/ported/structure_tests.blood` (`structure_codewords_binary_repr`) |
| `src/tests/structure.rs` | `structure_codewords_seed_27` | ported: `bqr/ported/structure_tests.blood` (`structure_codewords_seed_27`) |
| `src/tests/structure.rs` | `structure_codewords_seed_31` | ported: `bqr/ported/structure_tests.blood` (`structure_codewords_seed_31`) |
| `src/tests/structure.rs` | `structure_codewords_seed_51` | ported: `bqr/ported/structure_tests.blood` (`structure_codewords_seed_51`) |
| `src/tests/structure.rs` | `structure_codewords_seed_57` | ported: `bqr/ported/structure_tests.blood` (`structure_codewords_seed_57`) |
| `src/tests/structure.rs` | `placement` | ported: `bqr/ported/structure_tests.blood` (`placement`) |
| `src/tests/svg.rs` | `it_embeds_an_image_via_data_uri` | ported: `bqr/ported/bqr/svg_tests.blood` (`it_embeds_an_image_via_data_uri`) |
| `src/tests/svg.rs` | `check_svg_is_not_inverted` | ported: `bqr/ported/bqr/svg_tests.blood` (`check_svg_is_not_inverted`) |
| `src/tests/svg.rs` | `square_paths_use_crisp_edges` | ported: `bqr/ported/bqr/svg_tests.blood` (`square_paths_use_crisp_edges`) |
| `src/tests/svg.rs` | `svg_escapes_image_href` | ported: `bqr/ported/bqr/svg_tests.blood` (`svg_escapes_image_href`) |
| `src/tests/svg.rs` | `svg_escapes_colors` | ported: `bqr/ported/bqr/svg_tests.blood` (`svg_escapes_colors`) |
| `src/tests/svg.rs` | `svg_rounded_square_stroke_only_for_that_shape` | ported: `bqr/ported/bqr/svg_tests.blood` (`svg_rounded_square_stroke_only_for_that_shape`) |
| `src/tests/tables.rs` | `total_codewords_and_remainder_bits_match_geometry` | ported: `bqr/ported/tables_tests.blood` (`total_codewords_and_remainder_bits_match_geometry`) |
| `src/tests/tables.rs` | `block_structure_adds_up` | ported: `bqr/ported/tables_tests.blood` (`block_structure_adds_up`) |
| `src/tests/tables.rs` | `ec_levels_are_ordered` | ported: `bqr/ported/tables_tests.blood` (`ec_levels_are_ordered`) |
| `src/tests/tables.rs` | `generator_polynomials_match_definition` | ported: `bqr/ported/tables_tests.blood` (`generator_polynomials_match_definition`) |
| `src/tests/tables.rs` | `version_information_is_bch_18_6` | ported: `bqr/ported/tables_tests.blood` (`version_information_is_bch_18_6`) |
| `src/tests/tables.rs` | `format_information_is_bch_15_5_masked` | ported: `bqr/ported/tables_tests.blood` (`format_information_is_bch_15_5_masked`) |
| `src/tests/tables.rs` | `alignment_pattern_positions` | ported: `bqr/ported/tables_tests.blood` (`alignment_pattern_positions`) |
| `src/tests/tables.rs` | `cci_bits_match_table_3` | ported: `bqr/ported/tables_tests.blood` (`cci_bits_match_table_3`) |
| `src/tests/tables.rs` | `version_selection_matches_capacity` | ported: `bqr/ported/tables_tests.blood` (`version_selection_matches_capacity`) |
| `src/tests/tables.rs` | `largest_capacities_match_published_values` | ported: `bqr/ported/tables_tests.blood` (`largest_capacities_match_published_values`) |
| `src/tests/terminal.rs` | `ascii_output_matches_matrix` | ported: `io/ported/terminal_tests.blood` (`ascii_output_matches_matrix`) |
| `src/tests/terminal.rs` | `to_str_uses_selected_style` | ported: `io/ported/terminal_tests.blood` (`to_str_uses_selected_style`) |
| `src/tests/terminal.rs` | `style_detection` | ported: `io/ported/terminal_tests.blood` (`style_detection`) |
| `src/tests/terminal.rs` | `style_from_env_value` | ported: `io/ported/terminal_tests.blood` (`style_from_env_value`) |
| `src/tests/version.rs` | `version_format_l_mask0` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask0`) |
| `src/tests/version.rs` | `version_format_l_mask1` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask1`) |
| `src/tests/version.rs` | `version_format_l_mask2` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask2`) |
| `src/tests/version.rs` | `version_format_l_mask3` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask3`) |
| `src/tests/version.rs` | `version_format_l_mask4` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask4`) |
| `src/tests/version.rs` | `version_format_l_mask5` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask5`) |
| `src/tests/version.rs` | `version_format_l_mask6` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask6`) |
| `src/tests/version.rs` | `version_format_l_mask7` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask7`) |
| `src/tests/version.rs` | `version_format_m_mask0` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask0`) |
| `src/tests/version.rs` | `version_format_m_mask1` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask1`) |
| `src/tests/version.rs` | `version_format_m_mask2` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask2`) |
| `src/tests/version.rs` | `version_format_m_mask3` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask3`) |
| `src/tests/version.rs` | `version_format_m_mask4` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask4`) |
| `src/tests/version.rs` | `version_format_m_mask5` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask5`) |
| `src/tests/version.rs` | `version_format_m_mask6` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask6`) |
| `src/tests/version.rs` | `version_format_m_mask7` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask7`) |
| `src/tests/version.rs` | `version_format_q_mask0` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask0`) |
| `src/tests/version.rs` | `version_format_q_mask1` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask1`) |
| `src/tests/version.rs` | `version_format_q_mask2` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask2`) |
| `src/tests/version.rs` | `version_format_q_mask3` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask3`) |
| `src/tests/version.rs` | `version_format_q_mask4` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask4`) |
| `src/tests/version.rs` | `version_format_q_mask5` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask5`) |
| `src/tests/version.rs` | `version_format_q_mask6` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask6`) |
| `src/tests/version.rs` | `version_format_q_mask7` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask7`) |
| `src/tests/version.rs` | `version_format_h_mask0` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask0`) |
| `src/tests/version.rs` | `version_format_h_mask1` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask1`) |
| `src/tests/version.rs` | `version_format_h_mask2` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask2`) |
| `src/tests/version.rs` | `version_format_h_mask3` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask3`) |
| `src/tests/version.rs` | `version_format_h_mask4` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask4`) |
| `src/tests/version.rs` | `version_format_h_mask5` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask5`) |
| `src/tests/version.rs` | `version_format_h_mask6` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask6`) |
| `src/tests/version.rs` | `version_format_h_mask7` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask7`) |
| `src/tests/version.rs` | `version_format_l_mask0_version23` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask0_version23`) |
| `src/tests/version.rs` | `version_format_l_mask1_version29` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask1_version29`) |
| `src/tests/version.rs` | `version_format_l_mask2_version40` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask2_version40`) |
| `src/tests/version.rs` | `version_format_l_mask3_version8` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask3_version8`) |
| `src/tests/version.rs` | `version_format_l_mask4_version36` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask4_version36`) |
| `src/tests/version.rs` | `version_format_l_mask5_version22` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask5_version22`) |
| `src/tests/version.rs` | `version_format_l_mask6_version10` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask6_version10`) |
| `src/tests/version.rs` | `version_format_l_mask7_version17` | ported: `bqr/ported/version_tests.blood` (`version_format_l_mask7_version17`) |
| `src/tests/version.rs` | `version_format_m_mask0_version14` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask0_version14`) |
| `src/tests/version.rs` | `version_format_m_mask1_version30` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask1_version30`) |
| `src/tests/version.rs` | `version_format_m_mask2_version37` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask2_version37`) |
| `src/tests/version.rs` | `version_format_m_mask3_version22` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask3_version22`) |
| `src/tests/version.rs` | `version_format_m_mask4_version31` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask4_version31`) |
| `src/tests/version.rs` | `version_format_m_mask5_version13` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask5_version13`) |
| `src/tests/version.rs` | `version_format_m_mask6_version22` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask6_version22`) |
| `src/tests/version.rs` | `version_format_m_mask7_version7` | ported: `bqr/ported/version_tests.blood` (`version_format_m_mask7_version7`) |
| `src/tests/version.rs` | `version_format_q_mask0_version20` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask0_version20`) |
| `src/tests/version.rs` | `version_format_q_mask1_version33` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask1_version33`) |
| `src/tests/version.rs` | `version_format_q_mask2_version24` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask2_version24`) |
| `src/tests/version.rs` | `version_format_q_mask3_version18` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask3_version18`) |
| `src/tests/version.rs` | `version_format_q_mask4_version31` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask4_version31`) |
| `src/tests/version.rs` | `version_format_q_mask5_version17` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask5_version17`) |
| `src/tests/version.rs` | `version_format_q_mask6_version11` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask6_version11`) |
| `src/tests/version.rs` | `version_format_q_mask7_version15` | ported: `bqr/ported/version_tests.blood` (`version_format_q_mask7_version15`) |
| `src/tests/version.rs` | `version_format_h_mask0_version35` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask0_version35`) |
| `src/tests/version.rs` | `version_format_h_mask1_version15` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask1_version15`) |
| `src/tests/version.rs` | `version_format_h_mask2_version15` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask2_version15`) |
| `src/tests/version.rs` | `version_format_h_mask3_version7` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask3_version7`) |
| `src/tests/version.rs` | `version_format_h_mask4_version7` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask4_version7`) |
| `src/tests/version.rs` | `version_format_h_mask5_version20` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask5_version20`) |
| `src/tests/version.rs` | `version_format_h_mask6_version20` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask6_version20`) |
| `src/tests/version.rs` | `version_format_h_mask7_version17` | ported: `bqr/ported/version_tests.blood` (`version_format_h_mask7_version17`) |

Total active Rust tests: 222. Ported: 220. Not applicable: 2.
`src/tests/bytes.rs` also contains a commented-out `it_can_output_to_bytes_from_image`; it is not an active test.

## Doc examples (rustdoc + README)

| Origin | What it shows | Coverage / status |
|---|---|---|
| `src/lib.rs` 9-25 | Unicode terminal output (`QRBuilder`, `to_str`) | Ported as `io/ported/terminal_tests.blood` (`ascii_output_matches_matrix`, `to_str_uses_selected_style`); `to_str` is `to_text`/`to_ascii` here |
| `src/lib.rs` 29-48 | SVG `to_file` | `SvgOptions` + `to_svg` covered by `bqr/ported/bqr/svg_tests.blood`; `to_file` does not exist here (`io` has `write_text_file`) |
| `src/lib.rs` 52-73 | Image `to_file` | `bqr.image.Options` + `to_png` covered by `image/image_tests.blood`; `to_file` does not exist in `bqr.image` |
| `src/qr.rs` 216-227 | `QRBuilder` chain | Ported builder tests in `bqr/ported/builder_tests.blood`; our equivalent is `Options` + `encode` |
| `src/compact.rs` 14-31 | `KEEP_LAST` mask constant | Not applicable: `CompactQR`/`KEEP_LAST` not in our API; bit packing is covered by `bqr/ported/compact_tests.blood` via `BitWriter` |
| `src/convert/mod.rs` 24-29 | `ModuleFunction` square path | No dedicated test; `Shape.Command(fn)` exists and is exercised by the custom-shape SVG tests in `bqr/svg_tests.blood` |
| `src/convert/mod.rs` 73-85 | `Shape::Command` closure | No dedicated test; custom-shape SVG tests in `bqr/svg_tests.blood` exercise `Shape.Command` |
| `src/convert/mod.rs` 283-287 | `rgba2hex([0,0,0,255]) == "#000000"` | Covered by `bqr/color_tests.blood` (`rgba2hex matches fast_qr examples and alpha rules`) |
| `src/convert/svg.rs` 3-22 | SVG `to_file` | Same as `src/lib.rs` SVG example |
| `src/convert/image.rs` 3-23 | Image `to_file` | Same as `src/lib.rs` image example |
| `README.md` 31-47 | Rust Unicode output | Same as `src/lib.rs` Unicode example |
| `README.md` 53-71 | Rust SVG file | Same as `src/lib.rs` SVG example |
| `README.md` 77-97 | Rust image file | Same as `src/lib.rs` image example |
| `README.md` 111-138 | JavaScript wasm bindings | Not applicable: Blood library has no wasm/npm bindings |
| `README.md` 21-25, 103-107, 156-160 | cargo/npm shell commands | Build/tooling snippets, not library tests |

## Tests from qrcode, qrcodegen and qrcode-rs

Licences checked: `qrcode` 0.15.0 is MIT OR Apache-2.0 (`LICENSE-MIT.txt`, `LICENSE-APACHE.txt`),
`qrcodegen` 1.8.0 is MIT (its `src/lib.rs` has no `#[test]` functions and no tests directory),
`qrcode-rs` 2.3.0 and its `qrcode-core` 2.3.0 are MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).

| Crate / file | Source test | Port / status |
|---|---|---|
| qrcode 0.15.0 `src/bits.rs` | `test_push_number` | ported: `bqr/ported/qrcode_tests.blood` (`test_push_number`), through `BitWriter` |
| qrcode-core 2.3.0 `src/mode.rs` | `numeric_mode_validates_ascii_digits` | ported: `bqr/ported/qrcode_rs_tests.blood` (`numeric_mode_validates_ascii_digits`), via `fits_mode`/`best_mode` |
| qrcode-core 2.3.0 `src/mode.rs` | `alphanumeric_mode_validates_qr_alphabet` | ported: `bqr/ported/qrcode_rs_tests.blood` (`alphanumeric_mode_validates_qr_alphabet`) |
| qrcode-core 2.3.0 `src/mode.rs` | `byte_mode_accepts_any_bytes` | ported: `bqr/ported/qrcode_rs_tests.blood` (`byte_mode_accepts_any_bytes`) |
| qrcode-core 2.3.0 `src/bits.rs` | `byte_packing_matches_bit_reference_at_every_offset_and_version_group` | ported: `bqr/ported/qrcode_rs_tests.blood` (`byte_packing_matches_bit_reference_at_every_offset_and_version_group`), using an independent reference bit writer on our `encode_data` byte layout |
| qrcode-rs 2.3.0 `src/lib.rs` | `builder_forces_byte_mode` | ported: `bqr/ported/qrcode_rs_tests.blood` (`builder_forces_byte_mode`) |
| qrcode-rs 2.3.0 `src/lib.rs` | `force_mode_without_version_auto_selects` | ported: `bqr/ported/qrcode_rs_tests.blood` (`force_mode_without_version_auto_selects`); Kanji assertions omitted (no Kanji mode in our API) |
| qrcode-core 2.3.0 `src/bits.rs` | `tier_skipping_preserves_the_largest_valid_payloads` | ported: `bqr/ported/qrcode_rs_tests.blood` (`tier_skipping_preserves_the_largest_valid_payloads`); Kanji and max-version limit arguments omitted (not in our API) |

Not ported from these crates because they duplicate fast_qr tests already ported above:
`qrcode::ec::test_poly_mod_{1,2,3}` and `test_add_ec_{simple,complex}` (duplicate
`qrcode_poly_mod_*` / `structure_codewords_*`), `qrcode::bits` ISO 18004 numeric/alphanumeric examples
and `finish::test_hello_world` (duplicate `qrcode_iso_18004_*` / `qrcode_finish_hello_world`),
`qrcode::canvas` Annex I and functional-pattern fixtures (duplicate `qrcode_annex_i_forced_mask` and
`qrcode_*_patterns_*`), and `qrcode-rs`/`qrcode-core` Annex I (same fixture). Micro QR, Kanji, ECI,
structured append, plugin, renderer/batch/CLI and resource-limit tests are not applicable: our API
supports normal QR codes, numerical/alphanumeric/byte modes and has no such features or entry points.
