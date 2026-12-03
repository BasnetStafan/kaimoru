# 単体試験仕様書（UNIT_TEST_SPEC）

本書は、本プロジェクトの単体試験（Rust のユニットテスト）の一覧と実施記録である。
対象・試験観点・期待結果をテストごとに明記し、コードとの乖離を防ぐために
保守スクリプトで管理する。

## 運用方法

保守スクリプト: `scripts/ops/unit_test_spec.sh`

| コマンド | 内容 |
|---|---|
| `generate` | `cargo test --workspace -- --list` から一覧表を再構築する。既存ケースの ID と記入済みの内容は保持され、新規テストは新しい ID と（未記入）マーカー付きで追加される |
| `run` | `cargo test --workspace` を全件実行し、各ケースの結果と日付入りの実施記録を本書へ書き込む |
| `check` | 本書のケース一覧が `cargo test -- --list` と 1:1 で一致し、（未記入）が残っていないことを検証する（テスト追加後に必ず実行する） |

手順: テストを追加したら `generate` → 新規行の対象・観点・期待結果を記入 → `check` で検証。
試験を実施したら `run` で結果を記録する。

## 試験 ID の規約

- ID は `UT-001` 形式で、一覧への登場順に採番する。
- ID はケースの恒久的な識別子であり、**再利用しない**。テストが削除されても
  その ID は欠番のまま残る（採番済みの最大 ID は一覧の MAX_UT_ID マーカーで管理する）。
- 表はクレート → モジュールの順にグループ化している。

## ケース一覧

<!-- MAX_UT_ID: 491 -->
<!-- INVENTORY:BEGIN -->

### app / api::mcp

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-366 | api::mcp::tests::public_host_extracts_the_authority | api::mcp | スキーム・パス・明示ポート・ユーザー情報を含むベース URL | いずれの場合もベアな authority（ホストまたはホスト:ポート）が返されること | Pass |
| UT-367 | api::mcp::tests::public_host_rejects_urls_without_an_authority | api::mcp | authority を持たない URL（ベアなホスト、スキームのみ、スキーム＋パスのみ、空文字列） | いずれも None となり、MCP のホスト許可リストがフェイルクローズすること | Pass |
| UT-368 | api::mcp::tests::tool_definitions_match_the_shared_definitions | api::mcp | HTTP ルーターのツール一覧と共有 mcp-defs の一覧の比較（シリアライズし名前順にソート） | JSON が完全一致し、名前・説明・入力スキーマ・出力スキーマがすべて一致すること | Pass |

### app / api::mcp::tools

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-307 | api::mcp::tools::tests::defaults_are_valid | api::mcp::tools | （未記入） | （未記入） | Pass |
| UT-480 | repositories::product_image_repository::tests::second_image_map_picks_each_products_second_row | repositories::product_image_repository | カードホバー用の2枚目画像の選択 | 各商品の（並び順で）2行目だけが保持され、画像が1枚・0枚の商品はマップに含まれないこと | Pass |
| UT-320 | api::mcp::tools::tests::draft_refuses_bad_email_and_missing_name | validate_draft | 異常系 | 形式不正なメールアドレスは address.email を名指しして拒否され、空の姓は address.family_name を名指しして拒否されること | Pass |
| UT-321 | api::mcp::tools::tests::draft_refuses_bad_postal_phone_and_empty_key | validate_draft | 異常系 | 短い郵便番号と短い電話番号は各フィールドを名指しして拒否され、空の冪等キーは拒否されること | Pass |
| UT-308 | api::mcp::tools::tests::inverted_price_range_is_refused | api::mcp::tools | （未記入） | （未記入） | Pass |
| UT-309 | api::mcp::tools::tests::negative_price_is_refused | api::mcp::tools | （未記入） | （未記入） | Pass |
| UT-310 | api::mcp::tools::tests::page_below_one_is_refused | api::mcp::tools | （未記入） | （未記入） | Pass |
| UT-311 | api::mcp::tools::tests::unknown_sort_is_refused | api::mcp::tools | （未記入） | （未記入） | Pass |
| UT-461 | api::rate_limit::tests::keys_have_independent_budgets | api::rate_limit | キー別予算の独立性 | あるキーのウィンドウ予算を使い切っても他のキーは拒否されないこと：上限1ではキーa・bがそれぞれ1回通り、その後aが拒否されること | Pass |
| UT-462 | api::rate_limit::tests::window_allows_up_to_the_limit_then_refuses | api::rate_limit | ウィンドウ上限の強制 | 固定ウィンドウはキーごとに上限件数まで受け付け、同じウィンドウ内の次のリクエストを拒否すること | Pass |
| UT-463 | api::rate_limit::tests::window_resets_after_the_span | api::rate_limit | ウィンドウのリセット | ウィンドウ期間が経過すると、同じキーが再び受け付けられること（予算は新しいウィンドウで再開する） | Pass |
| UT-464 | api::v1::beacon::tests::beacon_accepts_a_full_report | api::v1::beacon | ビーコン報告の完全形式の検証 | message・theme_id・slot・path・stack を備えた報告が検証を通り、全フィールドがそのまま保持されること | Pass |
| UT-465 | api::v1::beacon::tests::beacon_accepts_a_minimal_report | api::v1::beacon | ビーコン報告の最小形式の検証 | message のみの報告が検証を通り、任意の theme_id は None のままであること | Pass |
| UT-466 | api::v1::beacon::tests::beacon_drops_a_report_without_a_message | api::v1::beacon | ビーコンのメッセージ必須条件 | message が欠落・空・文字列でない報告は破棄され、決してログに残らないこと | Pass |
| UT-467 | api::v1::beacon::tests::beacon_drops_oversized_or_misshapen_fields | api::v1::beacon | ビーコンのフィールド上限と形式 | メッセージが上限を超える場合、パスがサイト相対でない場合、theme_id が数値でない場合は報告が破棄されること——ログ専用ビーコンがインジェクションやログ氾濫の経路にならないこと | Pass |
| UT-322 | api::mcp::tools::tests::valid_draft_passes_and_trims | validate_draft | 正常系 | 完全な住所は通過し、前後の空白はトリムされ、空の建物名は空に畳まれること | Pass |

### app / api::stripe_webhook

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-001 | api::stripe_webhook::tests::reencoded_body_and_wrong_secret_reject | signature_valid（Stripe Webhook署名検証） | 異常系・改ざん検知 | 再エンコードした本文、別シークレット、形式不正なヘッダのいずれでも署名検証が false を返すこと | Pass |
| UT-002 | api::stripe_webhook::tests::stale_timestamp_rejects_even_with_a_valid_hmac | signature_valid | 境界値・リプレイ防止 | HMAC自体は有効でもタイムスタンプが許容幅（300秒）を超えると false を返すこと | Pass |
| UT-003 | api::stripe_webhook::tests::valid_signature_accepts_within_tolerance | signature_valid | 正常系 | 許容幅内の正しい署名は true を返すこと | Pass |

### app / controllers::storefront::login

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-004 | controllers::storefront::login::safe_next_order_tests::order_detail_paths_are_allowed | safe_next（ログイン後遷移先） | 正常系 | /mypage/orders/12 がそのまま遷移先として許可されること | Pass |
| UT-005 | controllers::storefront::login::safe_next_order_tests::order_like_paths_are_rejected | safe_next | 異常系 | 末尾スラッシュ、非数値ID、追加パス、クエリ付き、// 始まりの注文風パスはすべて None になること | Pass |
| UT-006 | controllers::storefront::login::safe_next_product_tests::product_like_paths_are_rejected | safe_next | 異常系 | 末尾スラッシュ、非数値、追加パス、クエリ付き、スラッグ形式の商品風パスはすべて None になること | Pass |
| UT-007 | controllers::storefront::login::safe_next_product_tests::product_paths_are_allowed | safe_next | 正常系 | /products/42 がそのまま許可されること | Pass |
| UT-008 | controllers::storefront::login::tests::allowlisted_pages_pass | safe_next | 正常系 | /mypage、/checkout、/mypage/orders が許可されること | Pass |
| UT-009 | controllers::storefront::login::tests::open_redirect_attempts_fall_back | safe_next | 異常系・オープンリダイレクト対策 | 外部URL、バックスラッシュ混入、/admin、未指定、空文字はすべて None（既定先へフォールバック）になること | Pass |

### app / middleware::admin_ip_guard

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-010 | middleware::admin_ip_guard::tests::cf_header_counts_only_from_a_loopback_peer | effective_ip | 正常系・異常系 | ループバック接続時のみ CF ヘッダの IP（203.0.113.7）を採用し、リモート接続では実 IP（198.51.100.9）を使うこと | Pass |
| UT-011 | middleware::admin_ip_guard::tests::cidr_v4_matches_the_whole_range | Entry::matches（CIDR照合） | 境界値 | /24 範囲の両端（.0 と .255）が一致し、範囲外（203.0.114.1）は一致しないこと | Pass |
| UT-012 | middleware::admin_ip_guard::tests::exact_v4_matches_only_itself | Entry::matches | 正常系・異常系 | 完全一致のアドレスのみ一致し、隣のアドレスは一致しないこと | Pass |
| UT-013 | middleware::admin_ip_guard::tests::families_never_cross_match | Entry::matches | 異常系 | IPv4 エントリは IPv6 アドレスに、IPv6 エントリは IPv4 アドレスに一致しないこと | Pass |
| UT-014 | middleware::admin_ip_guard::tests::invalid_entries_are_errors | Entry::parse | 異常系 | 非 IP 文字列、範囲外プレフィックス（/33、/129）、不正なサフィックス、空文字がすべてエラーになること | Pass |
| UT-015 | middleware::admin_ip_guard::tests::prefix_edges | Entry::parse / matches | 境界値 | /32 は本人のみ、/0 は全アドレスに一致すること | Pass |
| UT-016 | middleware::admin_ip_guard::tests::v6_exact_and_cidr | Entry::matches（IPv6） | 正常系・境界値 | ::1 の完全一致、2001:db8::/32 の範囲内一致と範囲外不一致が正しいこと | Pass |

### app / middleware::admin_permission_guard

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-017 | middleware::admin_permission_guard::tests::account_management_is_owner_only | gate_for（管理画面権限ゲート） | 検証・権限 | /admin/admins 配下は Gate::OwnerOnly になること | Pass |
| UT-018 | middleware::admin_permission_guard::tests::area_prefixes_cover_their_subpaths | gate_for | 検証・権限 | /admin/mail 配下はメール領域、/admin/settings/shop は設定領域のゲートになること | Pass |
| UT-019 | middleware::admin_permission_guard::tests::dashboard_and_account_paths_are_any_admin | gate_for | 検証・権限 | /admin、login、logout、profile、password は Gate::Any になること | Pass |
| UT-020 | middleware::admin_permission_guard::tests::prefixes_stop_at_segment_boundaries | gate_for | 境界値 | /admin/mailbox や /admin/settings2 は領域プレフィックスに化けず OwnerOnly になること | Pass |
| UT-021 | middleware::admin_permission_guard::tests::unlisted_paths_are_owner_only_by_default | gate_for | 検証・フェイルクローズ | 未掲載パスは既定で OwnerOnly に倒れること | Pass |

### app / middleware::csrf

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-022 | middleware::csrf::tests::every_form_is_served_and_text_between_is_kept | inject_tokens（CSRFトークン注入） | 正常系 | POST フォーム2つ両方にトークン字段が注入され、フォーム前後のテキストが保持されること | Pass |
| UT-023 | middleware::csrf::tests::get_form_is_left_alone | inject_tokens | 正常系 | GET フォームは変更されないこと | Pass |
| UT-024 | middleware::csrf::tests::htmx_form_without_method_gets_the_field | inject_tokens | 正常系 | method 属性のない hx-post フォームにもトークン字段が注入されること | Pass |
| UT-025 | middleware::csrf::tests::missing_token_is_none | submitted_token | 異常系 | トークン字段がなければ None を返すこと | Pass |
| UT-026 | middleware::csrf::tests::only_the_standard_safe_methods_skip_the_token | is_safe_method | 検証 | 標準の安全メソッドのみ true を返し、新奇なメソッドは false になること | Pass |
| UT-027 | middleware::csrf::tests::page_without_forms_is_unchanged | inject_tokens | 正常系 | フォームのないページは変更されないこと | Pass |
| UT-028 | middleware::csrf::tests::post_form_gets_the_field | inject_tokens | 正常系 | POST フォームにトークン字段が注入されること | Pass |
| UT-029 | middleware::csrf::tests::similar_field_names_do_not_match | submitted_token | 異常系 | 類似名のフィールドはトークンとして一致せず None になること | Pass |
| UT-030 | middleware::csrf::tests::token_found_among_other_fields | submitted_token | 正常系 | 他フィールドに混ざっていてもトークン値 abc123 を取り出せること | Pass |
| UT-031 | middleware::csrf::tests::token_found_as_only_field | submitted_token | 正常系 | 単独フィールドからトークン値 deadbeef を取り出せること | Pass |

### app / middleware::mcp_oauth

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-325 | middleware::mcp_oauth::tests::jwt_shape_is_two_separators_and_not_a_key | is_jwt_shaped | 境界値 | セパレータ「.」がちょうど2つのトークンが JWT 形式とみなされ、API キー（kmcp_ マーカー）、セパレータがそれより少ない／多いトークン、空トークンはみなされないこと | Pass |

### app / models::agent

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-032 | models::agent::tests::preset_form_values_round_trip | Preset::from_form_value | 変換 | 全プリセットが form_value 経由で往復し、未知の値 random は None になること | Pass |
| UT-033 | models::agent::tests::preset_weights_sum_to_one | Preset の重み定義 | 検証 | 各プリセットの重み合計が 1.0（誤差 1e-9 未満）であること | Pass |

### app / models::carrier

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-034 | models::carrier::tests::tracking_url_only_for_deep_linkable_carriers | tracking_url | 変換・異常系 | sagawa は追跡 URL を生成し、other と未知キャリアは None になること | Pass |

### app / models::content_page

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-360 | models::content_page::tests::type_label_names_landing_pages_and_keeps_kind_labels | models::content_page | 変換 | type_label：ランディングページは kind によらず「ランディングページ」と名付けられ、標準のカスタムページは「カスタムページ」、システムページは「固定ページ」のラベルを保つこと | Pass |
| UT-361 | models::content_page::tests::url_path_routes_each_type_to_its_namespace | models::content_page | 変換 | url_path：ランディングページは /lp/{slug} に、システムページは従来の固定パス（/guide、/legal）に、カスタムの標準ページは /pages/{slug} に解決されること | Pass |

### app / models::delivery

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-035 | models::delivery::tests::delivery_estimate_labels_come_from_the_window | earliest_delivery_label / delivery_window_range_label | 変換 | 基準日から「11月5日（木）」「11月5日（木）〜11月17日（火）」のラベルが得られること | Pass |
| UT-036 | models::delivery::tests::delivery_request_formats_each_shape | format_delivery_request | 変換 | 未指定は「指定なし（最短でお届け）」、日付のみ・時間帯付きはそれぞれの表示形式になること | Pass |
| UT-037 | models::delivery::tests::delivery_validation_rejects_tampering_and_pairing_breaks | validate_delivery_request | 異常系・改ざん検知 | 日付なしの時間帯指定は SlotNeedsDate、窓外の日付は WindowChanged、不正な日付・未知スロットは Invalid となり、正しい組は t1416 と「14時〜16時」を返すこと | Pass |
| UT-038 | models::delivery::tests::delivery_window_spans_plus_two_to_plus_fourteen | delivery_window | 境界値 | 最短が +2 日（11月5日）、最長が +14 日（11月17日）、候補が13日分であること | Pass |
| UT-039 | models::delivery::tests::holidays_push_the_earliest_date_and_leave_the_latest | delivery_window_with_holidays | 境界値 | 休業日により最短が11月6日へ繰り下がり最長は不変、休業日は候補から除外され、休業日の指定は検証エラーになること | Pass |
| UT-040 | models::delivery::tests::shipping_details_accept_empty_and_valid_pairs | validate_shipping_details | 正常系 | 空ペア、yamato＋追跡番号（前後空白を除去）、番号のみ、other のみが Ok になること | Pass |
| UT-041 | models::delivery::tests::shipping_details_reject_unknown_carrier_and_bad_numbers | validate_shipping_details | 異常系 | 未知キャリアは UnknownCarrier、空白入り・日本語混入・過長の番号は BadTrackingNumber になること | Pass |

### app / models::gift

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-042 | models::gift::tests::gift_lines_render_only_what_was_chosen | gift_display_lines / gift_mail_lines | 変換 | 未選択時は何も出力されず、のし＋名入れは「のし：御中元（名入れ：山田）」、メッセージのみはメール行だけが生成されること | Pass |
| UT-043 | models::gift::tests::gift_validation_accepts_each_shape | validate_gift_options | 正常系 | なし・のし＋名入れ・カードのみの各形状が受理され、ラベルと名入れが保持されること | Pass |
| UT-044 | models::gift::tests::gift_validation_rejects_tampering_pairing_and_overlong | validate_gift_options | 異常系 | 未知のしは UnknownNoshi、のし無しの名入れは NameWithoutNoshi、過長な名前・メッセージは TooLong 系エラーになること | Pass |

### app / models::order

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-045 | models::order::tests::order_numbers_carry_the_jst_date | Order::order_number | 変換 | 注文番号が JST 日付入りの AS-20261102-0001 形式になること | Pass |
| UT-046 | models::order::tests::order_numbers_parse_back | parse_order_number | 変換・異常系 | 正常形式は連番を返し、0000・桁不足・接頭辞違い・余分なセグメントは None、前後空白と小文字は許容されること | Pass |
| UT-047 | models::order::tests::payment_labels_follow_the_parcel | payment_status_label | 変換 | delivered のみ「代引き（回収済み）」、cancelled は「代引き（対象外）」、他は「代引き（未収）」になること | Pass |
| UT-048 | models::order::tests::placed_times_render_in_jst_regardless_of_process_timezone | placed_display / placed_long | 変換 | プロセスのタイムゾーンに依らず「2026/11/01 09:30」「2026年11月1日 09:30」と表示されること | Pass |
| UT-049 | models::order::tests::placed_times_roll_over_the_date_line_in_jst | placed_display | 境界値 | 日付を跨ぐ時刻でも JST で「2026/11/02 01:00」と表示されること | Pass |

### app / models::page_block

| Test ID | Test name (full path) | Target | Viewpoint | Expected result | Result |
|---|---|---|---|---|---|
| UT-411 | models::page_block::tests::a_children_key_on_a_leaf_is_refused_at_parse | models::page_block | グループ形状の検証 | children キーを持つ rich_text ブロック JSON が、標準の形式エラーでパース時に拒否されること： children を持てるのは group バリアントだけである | Pass |
| UT-427 | models::page_block::tests::block_types_cover_the_nineteen_types | models::page_block | ブロック種別レジストリの完全性 | 種別レジストリがちょうど19種別を保持し、ホームページ向けパックの4種別（product_grid、latest_posts、newsletter、recent_reviews）のいずれも空の編集用ブロックを返すこと | Pass |
| UT-412 | models::page_block::tests::a_group_inside_a_group_is_refused_at_parse_and_validate | models::page_block | グループのネスト検証 | 子に別の group を含む group は、パース（生 JSON）と検証（構築済みの値）の両方で拒否されること： コンテナは決してネストしない | Pass |
| UT-399 | models::page_block::tests::design_and_device_visibility_round_trip | models::page_block | デザインと表示設定の保存規律 | 全デフォルトのブロックは design キーも visibility キーも持たずにシリアライズされ、背景 muted・上パディング large・モバイルのみ表示のブロックは両オブジェクトをシリアライズして往復し、未知の design / visibility 値はパース時に拒否されること | Pass |
| UT-379 | models::page_block::tests::empty_and_blank_parse_to_no_blocks | models::page_block | 空入力の扱い | 空または空白のみの blocks 値は空リストにパースされること（ビルダーを使わない opt-out） | Pass |
| UT-413 | models::page_block::tests::excerpt_text_recurses_into_groups_in_order | models::page_block | グループを通した抜粋導出 | グループの前・中（子2件）・後のテキストブロックが文書順に子を所定の位置へ入れて結合され、非表示の子は何も寄与しないこと | Pass |
| UT-428 | models::page_block::tests::feed_block_counts_normalise_to_their_sets | models::page_block | フィードブロック件数の正規化 | latest_posts の件数が {2,3,4} の範囲外なら3に正規化されること；recent_reviews の件数6は保持されること（その集合は {3,4,6}） | Pass |
| UT-414 | models::page_block::tests::group_child_cap_is_enforced | models::page_block | グループの子上限 | リッチテキストの子11件のグループは検証に失敗し、10件は通ること | Pass |
| UT-415 | models::page_block::tests::group_with_children_parses_and_round_trips | models::page_block | グループの保存往復 | リッチテキストとスペーサーの子を持つグループが children 配列付きでシリアライズされ、等しい値に再パースされ、再帰的に3ブロックと数えられること | Pass |
| UT-400 | models::page_block::tests::hidden_shape_migrates_to_visibility_none | models::page_block | 保存済み hidden フラグの後方互換 | フラグのない旧形式は表示としてパースされキーなしで再シリアライズされ、hidden:true は visibility none としてパースされ hidden キーなしの "visibility":"none" としてシリアライズされ往復すること | Pass |
| UT-380 | models::page_block::tests::html_block_is_capped_but_not_inspected | models::page_block | HTML ブロックの規律 | 20,000 文字の上限を超える HTML は拒否され、上限以内で script マークアップを含む HTML は検査されずに検証を通ること（オーナーが指示した例外） | Pass |
| UT-401 | models::page_block::tests::new_block_types_validate | models::page_block | 新ブロック種別の検証 | slideshow・featured-product・columns・category-list の正しい集合が通り、スライド1枚・カラム5つ・重複したカテゴリ選択はそれぞれのメッセージで拒否されること | Pass |
| UT-429 | models::page_block::tests::newsletter_copy_is_capped_and_feeds_plain_text | models::page_block | ニュースレター文言の上限とプレーンテキスト化 | ニュースレターの見出しが120文字の上限を超えると検証エラーになること；有効なブロックの見出しと注記の両方が、派生プレーンテキスト（抜粋と RSS）に寄与すること | Pass |
| UT-430 | models::page_block::tests::product_grid_manual_mode_requires_picks_without_duplicates | models::page_block | 手動商品グリッドの検証 | ピックのない手動グリッドは拒否され、重複したピックも拒否され、異なる2件のピックはソースと順序を保持して検証を通ること | Pass |
| UT-431 | models::page_block::tests::product_grid_normalises_source_and_count_and_keeps_picks | models::page_block | 商品グリッドのソース・件数の正規化 | 未知のグリッドソースは newest に、{4,8,12} の範囲外の件数は8に正規化されること；保存済みの手動ピックは自動モードでもそのまま残ること（ソースを切り替えても失われない） | Pass |
| UT-381 | models::page_block::tests::parse_rejects_garbage_and_unknown_types | models::page_block | 不正ペイロードの拒否 | JSON でない入力と未知のブロック種別はどちらも、フォーム向けメッセージでパースに失敗すること | Pass |
| UT-392 | models::page_block::tests::plain_text_skips_hidden_blocks | models::page_block | 抜粋テキストの導出 | 非表示ブロックの語は導出されるプレーンテキストに決して届かず、表示ブロックの語は届くこと | Pass |
| UT-382 | models::page_block::tests::plain_text_skips_markup_and_silent_blocks | models::page_block | 抜粋テキストの導出 | プレーンテキストは hero・リッチテキスト・FAQ・CTA の語を集め、HTML・商品・カテゴリ・スペーサーブロックを完全にスキップすること | Pass |
| UT-383 | models::page_block::tests::storage_round_trips_through_parse | models::page_block | 保存形式の正規化 | パースしたリストを保存形式にシリアライズし、再度パースすると同一のリストに戻ること | Pass |
| UT-416 | models::page_block::tests::the_legacy_hidden_key_migrates_inside_groups_too | models::page_block | グループ内の旧 hidden キー | 旧 visibility 以前の hidden: true キーを持つ子を格納したグループは、その子を visibility none として読み込み、再シリアライズした保存形式は hidden キーを二度と書かないこと | Pass |
| UT-417 | models::page_block::tests::the_total_cap_counts_children | models::page_block | 総ブロック上限 | 子10件のグループ6つ（合計66ブロック）は総上限メッセージで失敗し、5つ（55）は通ること | Pass |
| UT-402 | models::page_block::tests::validate_preserves_visibility_none | models::page_block | 表示設定の検証パススルー | 検証がブロックを正規化しながら visibility none を保持すること | Pass |
| UT-384 | models::page_block::tests::validate_refuses_bad_urls_images_and_counts | models::page_block | フィールドルールの強制 | javascript: URL、外部画像パス、上限超過のリスト、上限超過の FAQ が、それぞれ名前付きエラーで拒否されること | Pass |
| UT-385 | models::page_block::tests::validate_trims_and_fills_defaults | models::page_block | 正規化 | 検証が文字列をトリムし、スペーサーのスタイルと画像の配置のデフォルトを補完すること | Pass |
| UT-478 | models::page_block::tests::design_defaults_serialize_to_nothing | models::page_block | ブロックデザインのデフォルト（配置＋カラースキーム） | すべてデフォルトのデザインはオブジェクト自体を出力せず、配置導入前のJSONは配置がデフォルトとして解釈され、選択したスキームと配置はシリアライズされて pb-bg-accent-solid と pb-align-center のラッパークラスに対応すること | Pass |

### app / models::payment

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-050 | models::payment::tests::capture_after_cancel_is_flagged_never_applied | next_status（決済状態遷移） | 状態遷移・異常系 | cancelled / expired への captured は適用せず FlagLateCapture になること | Pass |
| UT-051 | models::payment::tests::card_capture_moves_pending_to_paid | next_status | 状態遷移 | pending ＋ captured で Apply（PAID）になること | Pass |
| UT-052 | models::payment::tests::external_order_numbers_suffix_from_the_second_attempt | external_order_num_for | 変換 | 1回目はそのまま、2回目以降は -2、-3 のサフィックスが付くこと | Pass |
| UT-053 | models::payment::tests::failed_attempt_is_not_terminal | next_status | 状態遷移 | pending ＋ failed で FAILED、failed ＋ captured では PAID へ復帰できること | Pass |
| UT-054 | models::payment::tests::konbini_authorized_stays_pending | next_status | 状態遷移 | pending ＋ authorized では PENDING を維持すること | Pass |
| UT-055 | models::payment::tests::method_slugs_round_trip | PaymentMethod::from_slug / slug | 変換 | 全メソッドが slug 経由で往復し、bitcoin は None、既定値は Cod であること | Pass |
| UT-056 | models::payment::tests::paid_never_regresses | next_status | 状態遷移・冪等性 | paid はどのプロバイダ状態を受けても Ignore で後退しないこと | Pass |
| UT-057 | models::payment::tests::refunds_progress_from_captured_amounts | next_status | 状態遷移 | 一部返金で PARTIALLY_REFUNDED、全額返金で REFUNDED になること | Pass |
| UT-058 | models::payment::tests::terminal_states_only_refresh_themselves | next_status | 状態遷移 | expired / refunded は自己更新のみで、他の状態語は Ignore になること | Pass |
| UT-059 | models::payment::tests::unknown_provider_status_never_invents_a_state | next_status | 異常系 | 未知の状態語では現状態を維持し、新しい状態を作らないこと | Pass |
| UT-060 | models::payment::tests::zero_yen_komoju_payment_is_born_settled_without_a_session | initial_status_for / settles_without_session | 境界値 | 0円の KOMOJU 系は PAID で生まれセッション無しで確定し、1円は PENDING、COD は0円でも PENDING だがセッション無しであること | Pass |

### app / models::post

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-330 | models::post::tests::excerpt_derives_from_html_text | models::post | （未記入） | タグ付きの HTML 本文（保存済み抜粋なし） | Pass |
| UT-331 | models::post::tests::excerpt_derives_from_markdown_text | models::post | （未記入） | 見出し・リンク・強調マーカー付きの Markdown 本文（保存済み抜粋なし） | Pass |
| UT-346 | models::post::tests::excerpt_strips_embed_shortcodes | models::post | 埋め込みショートコードがある場合の抜粋導出と保存済み抜粋 | 整形済みの商品／カテゴリトークンを含む本文と保存済み抜粋（対照として不正なトークンも含む） | Pass |
| UT-332 | models::post::tests::excerpt_truncates_with_ellipsis | models::post | （未記入） | 120 文字を超える本文テキスト | Pass |
| UT-333 | models::post::tests::liveness_needs_published_and_arrived_date | models::post | （未記入） | 下書き／公開＋未来日／公開＋日付なし／公開＋過去日 | Pass |
| UT-334 | models::post::tests::state_labels_follow_the_derived_state | models::post | （未記入） | 各派生状態の記事が1件ずつ | Pass |
| UT-335 | models::post::tests::stored_excerpt_wins_over_derivation | models::post | （未記入） | 保存済み抜粋と異なる本文を持つ記事 | Pass |

### app / models::return_request

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-061 | models::return_request::tests::the_walk_is_linear_with_rejection_exits | legal_next_statuses / is_terminal | 状態遷移 | requested からは approved / rejected、inspected からは refunded のみ、refunded は次がなく、rejected は終端、approved は非終端であること | Pass |

### app / models::review

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-062 | models::review::tests::aggregate_averages_half_steps_too | ReviewAggregate の集計表示 | 変換 | 平均表示が「3.3」、星フィルが66%になること | Pass |
| UT-063 | models::review::tests::aggregate_rounds_to_one_decimal | ReviewAggregate の集計表示 | 変換 | 平均表示が「4.4」（小数1桁）、件数が5、星フィルが88%になること | Pass |
| UT-064 | models::review::tests::aggregate_with_no_reviews_has_no_average | ReviewAggregate の集計表示 | 異常系・空 | レビュー0件では平均が None、表示が空、星フィルが0%になること | Pass |
| UT-065 | models::review::tests::review_fill_percent_covers_half_steps | Review::stars_fill_percent | 変換 | 半刻み評価の星フィルが90%、100%、10%になること | Pass |

### app / models::shop_settings::theme_tests

| Test ID | Test name (full path) | Target | Viewpoint | Expected result | Result |
|---|---|---|---|---|---|
| UT-418 | models::shop_settings::theme_tests::an_unvalidated_accent_never_reaches_the_css | models::shop_settings::theme_tests | テーマ CSS のインジェクション安全性 | style ブレイクアウトを試みる未検証文字列を accent フィールドに持つテーマは、上書き CSS を一切出力しないこと： 出力に届くのは厳密に検証された #RRGGBB の accent だけである | Pass |
| UT-419 | models::shop_settings::theme_tests::defaults_emit_no_override | models::shop_settings::theme_tests | テーマのデフォルト出力 | 全ノブがデフォルトのテーマ設定は上書き CSS を出力せず、ストアフロントは組み込みの見た目をそのまま保つこと | Pass |
| UT-420 | models::shop_settings::theme_tests::enum_knobs_map_to_their_tokens | models::shop_settings::theme_tests | テーマのトークンマッピング | serif フォント + 角なし radius + wide 幅は serif スタック・ボタン radius 0px・wrap 1360px を出力し、pill radius は 999px に対応すること | Pass |

### app / models::tax

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-066 | models::tax::tests::floor_of_tax_exact_division_and_zero_cases | tax_from_inclusive（内税計算） | 金額計算・境界値 | 1,080円・8%で税80円、金額0では0、税率0では0になること | Pass |
| UT-067 | models::tax::tests::floor_of_tax_reference_values | tax_from_inclusive | 金額計算 | 500円・8%で37円、5,100円・10%で463円になること（切捨て） | Pass |
| UT-068 | models::tax::tests::shop_rounding_applies_to_the_tax_fraction | tax_from_inclusive | 金額計算 | 同一入力（500円・8%）で Round は37円、Ceil は38円と、店舗の端数設定が税の端数に効くこと | Pass |

### app / pii

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-069 | pii::tests::blind_index_is_deterministic_and_normalised | blind_index | 検証・暗号 | 正規化により同一メールアドレスが同一インデックス（64桁）になり、別の値は異なること | Pass |
| UT-070 | pii::tests::empty_and_legacy_values_pass_through | encrypt_with / decrypt_field | 変換・互換 | 空文字と旧形式の平文はそのまま通過すること | Pass |
| UT-071 | pii::tests::equal_plaintexts_encrypt_differently | encrypt_with | 検証・暗号 | 同一平文でも暗号文は毎回異なること（ランダム nonce） | Pass |
| UT-072 | pii::tests::round_trip_restores_the_value | encrypt_with / decrypt_with | 正常系 | 接頭辞付きで保存され、復号で元のメールアドレスに戻ること | Pass |
| UT-073 | pii::tests::tampered_ciphertext_fails_the_tag_check | decrypt_with | 異常系・改ざん検知 | 改ざんした暗号文と別キーでの復号はタグ検証でエラーになること | Pass |

### app / pricing

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-074 | pricing::tests::groups_thousands | format_with_symbol（金額表示） | 変換 | ¥2,980、¥1,234,567、¥500、¥0 と桁区切りされること | Pass |
| UT-075 | pricing::tests::keeps_the_minus_sign | format_with_symbol | 変換 | 負額が ¥-1,500 と符号を保持すること | Pass |
| UT-076 | pricing::tests::yen_word_symbol_follows_the_amount | format_with_symbol | 変換 | 記号「円」は金額の後ろに付き「500円」になること | Pass |

### app / services::admin::content_page_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-362 | services::admin::content_page_service::tests::create_accepts_both_layouts_and_carries_the_sitemap_switch | services::admin::content_page_service | 正常系 | 作成時の validate_page は layout の standard と landing の両方を受理し、in_sitemap をそのまま引き継ぐこと（新しい LP の false は false のまま、true は true のまま） | Pass |
| UT-363 | services::admin::content_page_service::tests::create_refuses_an_unknown_layout | services::admin::content_page_service | 異常系 | 作成時の validate_page は未知の layout を、layout に対するちょうど1件のフィールドエラー（ページの種別が不正です。）で失敗させ、他のエラーを出さないこと | Pass |
| UT-421 | services::admin::content_page_service::tests::template_assignment_parses_and_refuses_garbage | services::admin::content_page_service | テンプレート割り当てのパース | template_id 3 は Some(3) にパースされ、abc は template_id のフィールドエラー、空はテンプレートなしになること | Pass |
| UT-364 | services::admin::content_page_service::tests::update_never_validates_layout_because_it_never_writes_it | services::admin::content_page_service | 境界値 | 更新経路の validate_page は layout を決して検証しないこと（更新では決して書き込まれないため）：未知の layout 値でも layout エラーなしに通過すること | Pass |

### app / services::admin::home_content_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-077 | services::admin::home_content_service::tests::home_fingerprint_is_stable_and_reacts_to_edits | fingerprint（ホーム内容） | 検証 | 同内容は同一指紋、タイトル・ピン留め・画像の各変更で指紋が変わること | Pass |

### app / services::admin::mail_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-078 | services::admin::mail_service::tests::empty_fields_error_together | 管理メール検証 | 異常系 | 空の項目がまとめて4件エラーになること | Pass |
| UT-079 | services::admin::mail_service::tests::jst_local_parses_as_jst_wall_clock | 管理メールの日時解釈 | 変換 | 入力が JST の壁時計として解釈され UTC 01:30 に変換され、エラーがないこと | Pass |
| UT-080 | services::admin::mail_service::tests::script_only_body_fails_as_empty | 管理メール検証 | 異常系 | script のみの本文は body_html エラー（実質空）になること | Pass |
| UT-081 | services::admin::mail_service::tests::script_tag_is_sanitised_out_at_validation | 管理メール検証 | 検証・サニタイズ | script タグと alert が除去され、本文の「こんにちは」は保持されること | Pass |

### app / services::admin::menu_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-082 | services::admin::menu_service::tests::menu_fingerprint_is_stable_and_reacts_to_edits | fingerprint（メニュー） | 検証 | 同内容は同一指紋、ラベル変更と非表示化で指紋が変わること | Pass |

### app / services::admin::notice_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-083 | services::admin::notice_service::tests::body_limit_is_two_thousand_characters | validate_notice | 境界値 | 本文2,000字は Ok、超過は body エラー1件になること | Pass |
| UT-084 | services::admin::notice_service::tests::empty_title_and_body_error_together | validate_notice | 異常系 | タイトルと本文の空がまとめて2件エラーになること | Pass |
| UT-085 | services::admin::notice_service::tests::end_before_start_errors_on_the_end_field | validate_notice | 異常系 | 終了日が開始日より前だと display_to に「終了日は開始日以降の日付を選択してください」のエラー、同日は Ok であること | Pass |
| UT-086 | services::admin::notice_service::tests::garbage_date_is_an_error_not_an_open_end | validate_notice | 異常系 | 解釈不能な日付は display_from エラー1件になり、オープンエンドに化けないこと | Pass |
| UT-087 | services::admin::notice_service::tests::state_derivation_follows_flag_then_period | display_state | 状態導出 | 表示フラグ→期間の順で Hidden / Visible / OutOfPeriod が導出され、同日範囲は Visible になること | Pass |
| UT-088 | services::admin::notice_service::tests::title_limit_counts_characters_not_bytes | validate_notice | 境界値 | タイトル上限はバイト数でなく文字数で数えられること | Pass |

### app / services::admin::page_template_service

| Test ID | Test name (full path) | Target | Viewpoint | Expected result | Result |
|---|---|---|---|---|---|
| UT-422 | services::admin::page_template_service::tests::validate_refuses_a_group_inside_a_group | services::admin::page_template_service | テンプレートのブロック検証 | グループの中にグループをネストしたブロックを持つテンプレートは、ページのブロックとまったく同様に拒否されること | Pass |
| UT-423 | services::admin::page_template_service::tests::validate_requires_a_name_and_canonicalises_blocks | services::admin::page_template_service | テンプレート名と保存形式 | 空白のテンプレート名はフィールドエラーになり、正しい入力は名前をトリムしブロックを正規シリアライズ形式で保存すること | Pass |

### app / services::admin::post_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-336 | services::admin::post_service::tests::published_at_input_round_trips_through_jst | services::admin::post_service | （未記入） | UTC の瞬間をフォーム値に描画して解析し戻す | Pass |
| UT-337 | services::admin::post_service::tests::published_at_parses_jst_wall_time | services::admin::post_service | （未記入） | 秒あり・秒なしの datetime-local 値を JST の壁時計として読む | Pass |
| UT-338 | services::admin::post_service::tests::resolve_published_at_rules | services::admin::post_service | （未記入） | 日付なし公開（新規・既存の記事）、入力した日付、下書き保存 | Pass |
| UT-339 | services::admin::post_service::tests::slug_rule_matches_the_pages_bounds | services::admin::post_service | （未記入） | 2・3・61 文字のスラッグ | Pass |

### app / services::admin::product_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-481 | services::admin::image_service::tests::detects_each_raster_type_from_its_magic_bytes | uploaded_image_extension | 検証 | PNG、JPEG、GIF87a/89a、WebP をマジックバイトで判定できること | Pass |
| UT-482 | services::admin::image_service::tests::refuses_svg_and_other_non_raster_bytes | uploaded_image_extension | 異常系 | SVG、平文、空、WAVE は None になること | Pass |
| UT-483 | services::admin::image_service::tests::stored_name_falls_back_to_the_bare_uuid | 保存ファイル名生成 | 異常系 | 元名が使えない場合は UUID のみの stem になること | Pass |
| UT-484 | services::admin::image_service::tests::stored_name_keeps_japanese_letters | 保存ファイル名生成 | 変換 | 「夏用シャツ-」で始まり、日本語が保持されること | Pass |
| UT-485 | services::admin::image_service::tests::stored_name_prefixes_the_first_five_letters | 保存ファイル名生成 | 変換 | 先頭5文字「summe-」＋拡張子 .png になること | Pass |
| UT-486 | services::admin::image_service::tests::stored_name_sanitises_a_traversal_filename | 保存ファイル名生成 | 異常系・パストラバーサル対策 | 「evil-」で始まり、/ も \ も含まないこと | Pass |
| UT-487 | services::admin::image_service::tests::stored_name_uses_the_detected_extension_not_the_clients | 保存ファイル名生成 | 検証 | クライアント申告でなく検出した拡張子 .png が使われ、.jpeg を含まないこと | Pass |
| UT-488 | services::admin::image_service::tests::upload_paths_must_stay_inside_the_uploads_store | is_upload_path | 異常系 | uploads 外、.. を含むパス、外部 URL、不存在ファイルはすべて false になること | Pass |

### app / services::admin::rfm_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-312 | services::admin::rfm_service::tests::distinct_population_spreads_across_bands | services::admin::rfm_service | （未記入） | （未記入） | Pass |
| UT-313 | services::admin::rfm_service::tests::named_segments_first_match | services::admin::rfm_service | （未記入） | （未記入） | Pass |
| UT-314 | services::admin::rfm_service::tests::segment_counts_cover_every_member_once | services::admin::rfm_service | （未記入） | （未記入） | Pass |
| UT-315 | services::admin::rfm_service::tests::single_member_is_band_five_everywhere | services::admin::rfm_service | （未記入） | （未記入） | Pass |
| UT-316 | services::admin::rfm_service::tests::ties_always_share_a_band | services::admin::rfm_service | （未記入） | （未記入） | Pass |

### app / services::admin::shipping_csv_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-097 | services::admin::shipping_csv_service::tests::carrier_cells_accept_codes_and_labels | carrier_code_for_cell | 変換 | コード、日本語ラベル、前後空白付きを受け付け、dhl は None になること | Pass |
| UT-098 | services::admin::shipping_csv_service::tests::slot_codes_follow_each_carriers_bands | 時間帯コード変換 | 変換 | 業者ごとの時間帯コードになること（yamato の am は 0812、sagawa の am は 01、ゆうパックはラベル表記） | Pass |

### app / services::admin::shop_settings_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-432 | services::admin::shop_settings_service::tests::homepage_assignment_parses_empty_valid_and_garbage | services::admin::shop_settings_service | ホームページ割当てのパース | 設定バリデータが、空の割当てを None に、正のページ ID を Some(id) に、ゴミ値や負値を homepage_page_id のフィールドエラーに対応付けること | Pass |

### app / services::agent_approval_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-099 | services::agent_approval_service::tests::approval_expires_at_its_ttl_boundary | AgentApproval::is_expired | 境界値 | ちょうど TTL で期限切れ、+1秒は有効、-1秒は期限切れであること | Pass |
| UT-100 | services::agent_approval_service::tests::final_fingerprint_binds_method_fee_and_address | final_fingerprint | 検証 | 支払方法・手数料・住所のいずれの変更でも最終指紋が変わること | Fail |
| UT-101 | services::agent_approval_service::tests::final_fingerprint_trims_address_fields | final_fingerprint | 変換 | 住所項目の前後空白は指紋に影響しないこと | Pass |
| UT-102 | services::agent_approval_service::tests::final_snapshot_preserves_the_lines_binding | 承認スナップショット | 検証 | 作成時の lines_fingerprint、cod、郵便番号、代引き手数料330円が保持されること | Pass |
| UT-103 | services::agent_approval_service::tests::fingerprint_changes_when_a_line_is_added_or_removed | fingerprint_for | 検証 | 行の追加と空カートとの比較で指紋が変わること | Pass |
| UT-104 | services::agent_approval_service::tests::fingerprint_changes_with_each_bound_total | fingerprint_for | 検証 | 小計・送料・合計いずれの変更でも指紋が変わること | Pass |
| UT-105 | services::agent_approval_service::tests::fingerprint_changes_with_quantity_price_and_variant | fingerprint_for | 検証 | 数量・単価・バリアント ID の変更で指紋が変わること | Pass |
| UT-106 | services::agent_approval_service::tests::fingerprint_ignores_line_storage_order | fingerprint_for | 冪等性 | 行の格納順は指紋に影響しないこと | Pass |
| UT-107 | services::agent_approval_service::tests::fingerprint_ignores_non_purchasable_lines | fingerprint_for | 検証 | 下書き行と売り切れ行は指紋に影響しないこと | Pass |
| UT-108 | services::agent_approval_service::tests::fingerprint_is_deterministic_hex | fingerprint_for | 検証 | 決定的で、64桁の小文字16進文字列であること | Pass |
| UT-109 | services::agent_approval_service::tests::has_agent_line_requires_a_purchasable_agent_line | has_agent_line | 検証 | 購入可能なエージェント行がある場合のみ true になること | Pass |
| UT-110 | services::agent_approval_service::tests::snapshot_lines_follow_canonical_order | 承認スナップショット | 変換 | 行が ID 昇順（1、2）に並び、行合計が 2,980円と1,100円、支払方法と配送先は未確定（None）であること | Pass |

### app / services::agent_chat_rules

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-111 | services::agent_chat_rules::tests::affirmations_match_heads_and_comma_continuations | is_affirmation | 正常系 | 「はい」「はい、…」「お願いします」「そうして」「OK」「うん、いいよ」が肯定として一致すること | Pass |
| UT-112 | services::agent_chat_rules::tests::affirmations_refuse_lookalikes_and_other_speech | is_affirmation | 異常系 | 「はいそうです」「探して」、質問文、空文字は肯定に一致しないこと | Pass |
| UT-113 | services::agent_chat_rules::tests::closings_and_resets_match_their_phrases | is_closing / is_reset_request | 正常系・異常系 | 終了とリセットの定型句が一致し、条件付きの「ありがたいけど…」は終了に化けないこと | Pass |
| UT-114 | services::agent_chat_rules::tests::search_promises_match_the_stall_wording | promises_search | 正常系・異常系 | 検索を約束する文面が一致し、予算の質問や了承のみの文面は一致しないこと | Pass |
| UT-115 | services::agent_chat_rules::tests::transforms_read_presets_with_rating_first | follow_up_transform | 変換 | 評価優先は BestRated、安さは Cheapest、評価の言及が優先し、無関係な文は None になること | Pass |
| UT-116 | services::agent_chat_rules::tests::transforms_read_yen_amounts_as_budgets | follow_up_transform | 変換 | 「5000円」は5,000円、「1万円」は10,000円、全角数字とカンマ区切りも解釈され、金額のない文は None になること | Pass |

### app / services::agent_chat_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-117 | services::agent_chat_service::tests::a_closing_turn_never_searches_and_keeps_the_brief | チャット判断（decide） | 正常系 | 終了ターンは Reply（終了メッセージ）になり、検索せず brief 更新もないこと | Pass |
| UT-118 | services::agent_chat_service::tests::a_deliberate_preset_is_search_signal | has_signal | 検証 | 明示されたプリセットは検索シグナルになり、デフォルト brief は無シグナルであること | Pass |
| UT-119 | services::agent_chat_service::tests::a_follow_up_adjustment_re_runs_the_previous_search | チャット判断 | 正常系 | フォローアップの調整で前回検索が Cheapest で再実行されること | Pass |
| UT-120 | services::agent_chat_service::tests::a_narrowed_brief_gets_only_its_category_lines | プロンプト構築 | 検証 | 絞り込み済み brief のプロンプトには対象カテゴリの商品のみが入り、別商品は入らないこと | Pass |
| UT-121 | services::agent_chat_service::tests::a_promise_without_signal_stays_a_reply | チャット判断 | 異常系 | シグナルのない検索の約束は Reply のままになること | Pass |
| UT-122 | services::agent_chat_service::tests::a_promised_search_becomes_the_search | チャット判断 | 正常系 | 約束された検索は Search になること | Pass |
| UT-123 | services::agent_chat_service::tests::a_search_with_a_need_survives_the_downgrade | チャット判断 | 正常系 | ニーズのある検索はダウングレードされず Search を維持すること | Pass |
| UT-124 | services::agent_chat_service::tests::a_search_without_a_message_gets_the_default_lead_in | チャット判断 | 正常系 | メッセージのない検索は既定文「承知しました。お探しします。」と予算5,000円の設定になること | Pass |
| UT-125 | services::agent_chat_service::tests::a_signalless_search_is_downgraded_to_a_reply | チャット判断 | 異常系 | シグナルのない検索は Reply にダウングレードされること | Pass |
| UT-126 | services::agent_chat_service::tests::a_signalless_search_is_still_downgraded_after_the_rules | チャット判断 | 異常系 | ルール適用後でもシグナルのない検索は Reply にダウングレードされること | Pass |
| UT-127 | services::agent_chat_service::tests::accumulated_needs_keep_a_follow_up_search_alive | チャット判断 | 正常系 | 蓄積したニーズがフォローアップ検索を Search のまま維持すること | Pass |
| UT-128 | services::agent_chat_service::tests::an_affirmation_after_a_question_forces_the_search | チャット判断 | 正常系 | 質問のあとの肯定は検索を強制すること | Pass |
| UT-129 | services::agent_chat_service::tests::an_affirmation_without_signal_changes_nothing | チャット判断 | 異常系 | シグナルのない肯定は何も変えず Reply のままであること | Pass |
| UT-130 | services::agent_chat_service::tests::an_unknown_category_update_is_dropped | brief 更新の解釈 | 異常系 | 未知カテゴリの更新は捨てられ（None）、正規カテゴリ「グッズ」は Set になること | Pass |
| UT-131 | services::agent_chat_service::tests::budget_zero_clears_and_a_numeric_string_sets | brief 更新の解釈 | 変換・境界値 | 予算0で Clear、数値文字列で Set（8,000円）、負数は None になること | Pass |
| UT-132 | services::agent_chat_service::tests::clearing_a_brief_item_removes_exactly_that_item | clear_brief_item | 正常系・異常系 | 項目ごとに正確に除去され（予算、条件「防水」、カテゴリ）、未知項目と再除去は None、他の項目は保持されること | Pass |
| UT-133 | services::agent_chat_service::tests::fenced_json_still_parses | parse_decision | 変換 | コードフェンス付き JSON でも Reply として解釈できること | Pass |
| UT-134 | services::agent_chat_service::tests::merge_marks_a_preset_update_explicit | brief のマージ | 検証 | マージで preset_explicit が立つこと | Pass |
| UT-135 | services::agent_chat_service::tests::merge_sets_clears_and_keeps | brief のマージ | 正常系 | 設定・クリア・保持が各項目に正しく適用されること | Pass |
| UT-136 | services::agent_chat_service::tests::parses_a_search_decision_with_brief_updates | parse_decision | 変換 | Search と、予算10,000円・カテゴリ・必須条件・Cheapest の更新が抽出されること | Pass |
| UT-137 | services::agent_chat_service::tests::parses_an_ask_decision_with_no_updates | parse_decision | 変換 | Ask とメッセージが抽出され、更新はないこと | Pass |
| UT-138 | services::agent_chat_service::tests::the_digest_cap_truncates_with_a_remainder_line | プロンプト構築（ダイジェスト） | 境界値 | 上位2点のみが入り、「（ほか1点）」の残数行が付くこと | Pass |
| UT-139 | services::agent_chat_service::tests::the_question_budget_forces_a_search_once_asking_is_spent | チャット判断 | 境界値 | 質問予算を使い切ると Search になること | Pass |
| UT-140 | services::agent_chat_service::tests::the_question_budget_keeps_asking_when_there_is_no_signal | チャット判断 | 正常系 | シグナルがなければ Ask を継続すること | Pass |
| UT-141 | services::agent_chat_service::tests::the_system_prompt_carries_the_grounding_and_the_state | システムプロンプト構築 | 検証 | カテゴリ・条件・予算・JSON 指示・在庫行を含み、対象外の商品は含まないこと | Pass |
| UT-142 | services::agent_chat_service::tests::unusable_output_is_refused | parse_decision | 異常系 | 非 JSON、action 欠落、未知の action、空メッセージはすべてエラーになること | Pass |

### app / services::agent_run_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-143 | services::agent_run_service::tests::a_brief_without_a_budget_fits_everything | 予算投影 | 正常系 | 予算のない brief では合計3,530円がそのまま収まること | Pass |
| UT-144 | services::agent_run_service::tests::budget_cap_is_hard_and_the_overage_is_exact | 予算投影 | 金額計算・境界値 | 予測が3,530円、超過が正確に530円と算出されること | Pass |
| UT-145 | services::agent_run_service::tests::budget_projection_counts_the_owners_existing_lines | 予算投影 | 金額計算 | 既存行を含めて超過550円、送料0円、合計5,550円になること | Pass |
| UT-146 | services::agent_run_service::tests::keyword_match_never_satisfies_a_must_have | ニーズ照合（スコアリング） | 検証 | キーワード一致は必須条件を満たさず（met 0）、未達の「防水」が報告されること | Pass |
| UT-147 | services::agent_run_service::tests::must_have_relaxation_reports_the_unmet_needs | ニーズ照合の緩和 | 正常系 | 緩和で対象が2件になり未達が報告され、完全一致では未達がないこと | Pass |
| UT-148 | services::agent_run_service::tests::negated_keyword_does_not_match_but_a_positive_mention_does | keyword_matches | 異常系・正常系 | 否定文脈は一致せず、肯定的な言及は一致し、撥水のみの文は一致しないこと | Pass |
| UT-149 | services::agent_run_service::tests::pool_match_requires_some_need_credit | pool_has_need_match | 検証 | ニーズクレジットのないプールは不一致になること | Pass |
| UT-150 | services::agent_run_service::tests::price_score_normalises_across_the_pool | 価格スコア | 変換 | プール内最安が1.0、最高が0.0、同額なら全て1.0になること | Pass |
| UT-151 | services::agent_run_service::tests::rating_score_is_smoothed_toward_the_prior | smoothed_rating | 変換 | 未評価は事前値のまま、評価は事前値方向へ平滑化されること（5.0が1件で40/11、4.8が200件で995/210） | Pass |
| UT-152 | services::agent_run_service::tests::run_cap_refuses_the_eleventh_start_inside_an_hour | try_begin_run | 境界値・回数制限 | 同一セッションで1時間に11回目の開始が拒否され、別セッションは開始できること | Pass |
| UT-153 | services::agent_run_service::tests::tag_match_earns_full_credit_keyword_only_partial | ニーズクレジット | 変換 | タグ一致は1.0、キーワード一致は0.5のクレジットになること | Pass |
| UT-154 | services::agent_run_service::tests::unrated_products_score_on_the_prior | rating_or_prior | 変換 | 未評価と件数0は3.5、実評価があれば実値が使われ、スコアが0.7になること | Pass |
| UT-155 | services::agent_run_service::tests::variant_choice_defaults_to_most_stock_unless_a_need_names_a_label | バリアント選択 | 正常系 | 既定は在庫最多のバリアント（ID 12）、ニーズがラベルを指せばそのバリアント（ID 11）になること | Pass |

### app / services::api_key_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-317 | services::api_key_service::tests::malformed_tokens_are_refused | parse_token | 異常系 | マーカーを持たないもの、シークレット部分を持たないもの、短いまたは16進数でないシークレット、空入力はいずれも拒否される（None）こと | Pass |
| UT-318 | services::api_key_service::tests::minted_token_parses_back | parse_token | 正常系 | 発行したトークンが自身のプレフィックス（16進数12文字）とシークレット（16進数64文字）に分割して戻ること | Pass |

### app / services::blog_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-489 | services::api_cart_service::tests::cart_render_serializes_cart_fields_and_shipping_progress | services::api_cart_service | カートドロワーの描画ペイロード | 描画ペイロードはカート自身のフィールドをフラットにシリアライズし、カートページと同じ totals 呼び出しから得た送料無料の閾値と残額を併せて持つこと | Pass |
| UT-340 | services::blog_service::tests::feed_escapes_operator_text | services::blog_service | （未記入） | &、<、> を含む記事タイトルと抜粋 | Pass |
| UT-341 | services::blog_service::tests::feed_renders_channel_and_items_with_absolute_links | services::blog_service | （未記入） | 公開中の記事1件とベース URL | Pass |
| UT-347 | services::blog_service::tests::render_body_marks_embeds_and_caches_no_form | services::blog_service | レンダリングキャッシュの埋め込み契約（CMS_SPEC §8） | 商品ショートコードとカテゴリショートコードを1つずつ含む Markdown 記事 | Pass |
| UT-342 | services::blog_service::tests::rfc822_label_is_gmt_english | services::blog_service | （未記入） | 既知の UTC の瞬間（2026-11-28 12:00 UTC） | Pass |

### app / services::cart_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-156 | services::cart_service::tests::all_free_shipping_lines_pay_no_shipping | カート金額計算 | 金額計算 | 全行が送料無料対象なら送料0円、無料までの残額も0円になること | Pass |
| UT-157 | services::cart_service::tests::discount_is_capped_at_the_subtotal | カート金額計算 | 金額計算・境界値 | 割引は小計1,000円で頭打ちになり、合計は送料＋代引き手数料の880円になること | Pass |
| UT-158 | services::cart_service::tests::empty_cart_is_all_zero | カート金額計算 | 境界値・空 | 空カートは合計も代引き手数料も0円になること | Pass |
| UT-159 | services::cart_service::tests::komoju_methods_never_carry_the_cod_fee | カート金額計算 | 金額計算 | KOMOJU 系の方法では代引き手数料が常に0円で、COD を選んだ場合のみ330円が加わること | Pass |
| UT-160 | services::cart_service::tests::no_method_chosen_yet_carries_no_cod_fee | カート金額計算 | 金額計算 | 支払方法が未選択の間は代引き手数料0円、合計3,530円になること | Pass |
| UT-161 | services::cart_service::tests::off_sale_lines_are_excluded_from_totals | カート金額計算 | 検証 | 販売終了の行は小計から除外されること（1,000円） | Pass |
| UT-162 | services::cart_service::tests::physical_below_threshold_pays_shipping_and_cod | カート金額計算 | 金額計算 | 小計2,980円、送料550円、代引き330円、合計3,860円、無料までの残額2,020円になること | Pass |
| UT-163 | services::cart_service::tests::shipping_is_free_exactly_at_the_threshold | カート金額計算 | 境界値 | 小計がちょうど5,000円で送料無料になること | Pass |
| UT-164 | services::cart_service::tests::sold_out_lines_are_excluded_from_totals | カート金額計算 | 検証 | 売り切れの行は小計から除外されること（1,000円） | Pass |
| UT-165 | services::cart_service::tests::tax_breakdown_decomposes_the_same_total | カート税内訳 | 金額計算 | 合計3,860円が標準税率1区分に分解され、課税対象3,860円・税350円になること | Pass |
| UT-166 | services::cart_service::tests::tax_breakdown_mixed_classes_floor_of_tax | カート税内訳 | 金額計算 | 合計4,940円が標準（税350円）と軽減（税80円）に分解され、税合計が430円になること | Pass |
| UT-167 | services::cart_service::tests::zero_priced_lines_still_pay_the_flat_shipping_fee | カート金額計算 | 金額計算・境界値 | 小計0円でも定額送料550円が課され、無料までの残額は5,000円になること | Pass |

### app / services::coupon_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-168 | services::coupon_service::tests::absent_scope_target_blocks_a_product_coupon | クーポン適用判定 | 異常系 | 対象商品がカートに無い商品クーポンは適用されないこと | Pass |
| UT-169 | services::coupon_service::tests::caps_and_minimum_block_a_candidate | クーポン適用判定 | 境界値 | 上限と最低金額に届かない候補は適用されないこと | Pass |
| UT-170 | services::coupon_service::tests::entered_code_beats_automatic_in_the_same_class | クーポン適用判定 | 検証 | 同クラスでは自動付与より入力コードが優先され、割引が300円になること | Pass |
| UT-171 | services::coupon_service::tests::free_shipping_does_not_apply_when_shipping_is_already_free | クーポン適用判定 | 異常系 | 既に送料無料のときは送料クーポンが適用されないこと | Pass |
| UT-172 | services::coupon_service::tests::order_percent_prices_after_the_product_discount | クーポン金額計算 | 金額計算 | 注文 % クーポンは商品割引の後に適用され450円、総割引は950円になること | Pass |
| UT-173 | services::coupon_service::tests::product_percent_prices_from_the_scoped_basis | クーポン金額計算 | 金額計算 | 商品 % クーポンは対象範囲の基礎額から200円を割り引くこと | Pass |
| UT-174 | services::coupon_service::tests::three_classes_combine_on_one_cart | クーポン適用判定 | 正常系 | 3クラスが1つのカートに併用でき、割引500円・送料割引550円になること | Pass |

### app / services::form_ticket_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-175 | services::form_ticket_service::tests::set_stamp_is_deterministic | stamp_of | 検証 | 同一の集合は同一スタンプ、別の集合は異なるスタンプになること | Pass |
| UT-176 | services::form_ticket_service::tests::set_stamp_keeps_field_boundaries | stamp_of | 検証 | ["ab","c"] と ["a","bc"] など、字段境界を跨ぐ同一化が起きないこと | Pass |
| UT-177 | services::form_ticket_service::tests::set_stamp_reacts_to_int_and_flag_fields | スタンプ生成 | 検証 | 数値とフラグの変更でスタンプが変わり、同値は同一になること | Pass |

### app / services::komoju_client

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-178 | services::komoju_client::tests::payment_objects_translate_at_the_boundary | KOMOJU 支払オブジェクト変換 | 変換 | id が pay_123、金額4,740円、案内 URL、支払期限が UTC 表記に変換されること | Pass |
| UT-179 | services::komoju_client::tests::rfc3339_timestamps_parse_as_given | parse_komoju_time | 変換・異常系 | RFC3339 の時刻がそのまま解釈され、不正な文字列は None になること | Pass |

### app / services::marketing_mail_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-180 | services::marketing_mail_service::tests::escape_html_neutralises_markup_characters | escape_html | 検証・サニタイズ | <、>、&、" がエスケープされること | Pass |
| UT-181 | services::marketing_mail_service::tests::member_name_cannot_expand_a_product_block | expand_product_blocks | 異常系・注入対策 | 会員名に含まれる {{product:2}} は展開されずリテラルのまま残り、後続の文も保持されること | Pass |
| UT-182 | services::marketing_mail_service::tests::rewrite_hrefs_wraps_only_the_listed_urls | rewrite_hrefs | 変換 | 対象 URL のみがトラッキング URL に書き換えられ、解除 URL も対象形式に含まれること | Pass |
| UT-183 | services::marketing_mail_service::tests::substitute_escapes_the_name_only_for_html | substitute（変数置換） | 検証・サニタイズ | HTML 版では会員名がエスケープされ、テキスト版では素のまま置換されること | Pass |
| UT-184 | services::marketing_mail_service::tests::substitute_replaces_both_variables | substitute | 変換 | 名前と解除 URL の両変数が置換されること | Pass |
| UT-185 | services::marketing_mail_service::tests::trackable_hrefs_skips_unsubscribe_and_dedupes | trackable_hrefs | 変換 | 解除リンクを除き、重複を除いて対象 URL が抽出されること | Pass |
| UT-186 | services::marketing_mail_service::tests::unterminated_product_block_stays_literal | expand_product_blocks | 異常系 | 未終了のブロックはリテラルのまま残り、解釈不能な ID のブロックは除去されること | Pass |

### app / services::mcp_cart_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-319 | services::mcp_cart_service::tests::cart_handles_carry_the_prefix | カートハンドルの形式 | 境界値 | ハンドルのプレフィックスは mcp_ でランダムな16進数32文字、クレームトークンは16進数64文字であること | Pass |

### app / services::mcp_oauth_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-326 | services::mcp_oauth_service::tests::scope_claim_accepts_both_wire_shapes | scope_claim | 正常系 | scope クレームが、プロバイダが送りうる両方のワイヤ形式（空白区切りの1文字列と、文字列の JSON 配列）から解析できること | Pass |
| UT-327 | services::mcp_oauth_service::tests::scope_strings_split_on_whitespace | scope_claim | 境界値 | scope 文字列が空白の連続で分割され、空の scope 文字列は空の scope リストになること | Pass |

### app / services::mcp_order_draft_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-323 | services::mcp_order_draft_service::tests::address_builds_a_guest_flow_with_the_method_chosen | DraftAddress::to_checkout_flow | 正常系 | 保存された住所が、その項目を持ち、選択した支払い方法が選択済みとマークされ、既定の配送時間帯を持つゲスト用 CheckoutFlow になること | Pass |
| UT-324 | services::mcp_order_draft_service::tests::address_json_round_trips | DraftAddress serde | 正常系 | 住所が JSON の往復（下書きテーブルが保存する形式）を変更なく生き残ること | Pass |

### app / services::mcp_principal

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-328 | services::mcp_principal::tests::principal_keys_carry_their_namespace | principal_key | 正常系 | API キーのプリンシパルは key:<id>、OAuth のプリンシパルは oauth:<sub> と表され、数値の OAuth サブジェクトでもキー ID と衝突しないこと | Pass |
| UT-329 | services::mcp_principal::tests::provenance_columns_follow_the_kind | api_key_id / oauth_subject | 正常系 | 各プリンシパルは自種別の来歴のみを報告する（API キーはキー ID、OAuth はサブジェクト、他方については None）こと | Pass |

### app / services::member_account_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-187 | services::member_account_service::tests::birth_date_parsing | parse_birth_date | 変換・異常系 | 空は None、ISO 形式は Some、スラッシュ形式はエラーになること | Pass |
| UT-188 | services::member_account_service::tests::every_bad_field_is_reported_at_once | validate_details | 異常系 | password、カナ、郵便番号、電話の不正が一括で報告されること | Pass |
| UT-189 | services::member_account_service::tests::password_needs_a_letter_and_a_digit | validate_details | 検証 | 英字と数字を欠くパスワードは password エラーになること | Pass |
| UT-190 | services::member_account_service::tests::valid_details_have_no_errors | validate_details | 正常系 | 正しいフォームはエラーがないこと | Pass |

### app / services::notification_template_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-191 | services::notification_template_service::tests::code_default_matches_legacy | render_default（認証コード） | 検証・回帰 | 認証コードメールのデフォルト文面が従来文面と完全一致すること（コード123456、有効期限10分） | Pass |
| UT-192 | services::notification_template_service::tests::konbini_default_matches_legacy | render_default（コンビニ案内） | 検証・回帰 | コンビニ支払い案内のデフォルト文面が従来文面と完全一致すること | Pass |
| UT-193 | services::notification_template_service::tests::order_confirmation_default_matches_legacy | render_default（注文確認） | 検証・回帰 | 注文確認メールのデフォルト文面が従来文面と完全一致すること | Pass |
| UT-194 | services::notification_template_service::tests::payment_confirmation_default_matches_legacy | render_default（支払完了） | 検証・回帰 | 支払完了メールのデフォルト文面が従来文面と完全一致すること | Pass |
| UT-195 | services::notification_template_service::tests::shipping_default_matches_legacy_full | render_default（発送通知・宛名付き） | 検証・回帰 | 発送通知（宛名付き）のデフォルト文面が従来文面と完全一致すること | Pass |
| UT-196 | services::notification_template_service::tests::shipping_default_matches_legacy_plain | render_default（発送通知・プレーン） | 検証・回帰 | 発送通知（プレーン）のデフォルト文面が従来文面と完全一致すること | Pass |
| UT-197 | services::notification_template_service::tests::sole_tag_line_with_empty_value_drops | render_text | 変換 | 値が空のタグだけの行は行ごと落ちること（結果が「店\n」になる） | Pass |
| UT-198 | services::notification_template_service::tests::validation_rejects_unknown_and_missing_required | validate_template | 異常系 | 未知タグと必須タグの欠落は body エラーになり、正しいテンプレートは Ok であること | Pass |

### app / services::order_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-199 | services::order_service::tests::bad_postal_and_phone_are_both_reported | validate_delivery | 異常系 | 郵便番号と電話の不正が両方まとめて報告されること | Pass |
| UT-200 | services::order_service::tests::empty_flow_fields_are_filled_from_the_profile | 配送先の補完 | 正常系 | 空欄がプロフィール（山田、1500001、東京都、電話番号）で補完されること | Pass |
| UT-201 | services::order_service::tests::entered_fields_survive_the_fill | 配送先の補完 | 検証 | 入力済みの市区町村は保持され、空欄のみが補完されること | Pass |
| UT-202 | services::order_service::tests::guest_with_a_second_at_sign_fails_on_email | validate_delivery | 異常系 | @ を2つ含むメールアドレスは email エラー1件になること | Pass |
| UT-203 | services::order_service::tests::guest_without_email_fails_on_email_only | validate_delivery | 異常系 | メールアドレスのないゲストは email エラー1件のみになること | Pass |
| UT-204 | services::order_service::tests::member_needs_no_email_field | validate_delivery | 正常系 | 会員はメールアドレス欄なしで検証を通過すること | Pass |
| UT-205 | services::order_service::tests::overlong_delivery_fields_fail_per_field | validate_delivery | 境界値 | 過長な氏名・市区町村・建物名が各フィールドでエラーになること | Pass |
| UT-206 | services::order_service::tests::slot_without_a_date_fails_on_the_date_field | validate_delivery | 異常系 | 日付のない時間帯指定は delivery_date エラー1件になること | Pass |
| UT-207 | services::order_service::tests::unknown_slot_code_fails_on_the_slot_field | validate_delivery | 異常系 | 未知の時間帯コードは delivery_slot エラー1件になること | Pass |
| UT-208 | services::order_service::tests::valid_guest_flow_passes | validate_delivery | 正常系 | 正しいゲスト情報はエラーがないこと | Pass |

### app / services::page_block_service

| Test ID | Test name (full path) | Target | Viewpoint | Expected result | Result |
|---|---|---|---|---|---|
| UT-424 | services::page_block_service::tests::a_group_renders_its_children_in_order_and_skips_hidden | services::page_block_service | グループの描画 | グループは表示中の子をグループセクションの中に順序どおり描画し、非表示の子と完全に非表示のグループは何も描画しないこと | Pass |
| UT-403 | services::page_block_service::tests::design_wrapper_carries_the_preset_classes | services::page_block_service | デザインラッパーの描画 | デザイン済みブロックは背景・パディング・幅のクラスを持つラッパーの中に描画され、全デフォルトのブロックはラッパーなしで描画されること | Pass |
| UT-404 | services::page_block_service::tests::device_visibility_wraps_but_none_is_skipped | services::page_block_service | デバイス別表示の描画 | PC のみブロックは pb-vis-desktop ラッパーの中、モバイルのみは pb-vis-mobile の中に描画され、visibility none のブロックは完全に省略されること | Pass |
| UT-386 | services::page_block_service::tests::faq_renders_pairs_as_details | services::page_block_service | FAQ の描画 | FAQ ブロックはペアを details/summary として描画し、回答の Markdown がレンダリングされること | Pass |
| UT-433 | services::page_block_service::tests::feed_blocks_emit_their_markers | services::page_block_service | フィードブロックのマーカー出力 | マーカー付き描画が、グリッド・記事ブロック・レビューブロックの並びに対して <!--pb-grid:0-->、<!--pb-posts:1-->、<!--pb-reviews:2--> を出力し、展開パスが一覧から各ブロックを解決できること | Pass |
| UT-387 | services::page_block_service::tests::hero_renders_headline_and_cta | services::page_block_service | Hero の描画 | hero ブロックが見出しと CTA リンクを描画すること | Pass |
| UT-388 | services::page_block_service::tests::html_block_passes_through_verbatim | services::page_block_service | HTML ブロックの描画 | HTML ブロックのマークアップが一字一句そのまま描画結果に渡ること | Pass |
| UT-425 | services::page_block_service::tests::markers_inside_a_group_carry_the_child_path | services::page_block_service | グループ内のカタログマーカー | 唯一の子が featured product のグループはパス名マーカー <!--pb-featured:0.0--> を描画し、マーカー走査がパスを返し、そのパスがブロックへ解決し戻ること | Pass |
| UT-405 | services::page_block_service::tests::new_types_render_and_emit_markers | services::page_block_service | 新種別の描画とマーカー | slideshow はスライドとキャプションを、columns はタイトルを描画し、featured-product と category-list ブロックは一括展開用のインデックスマーカーを出力すること | Pass |
| UT-434 | services::page_block_service::tests::newsletter_block_renders_the_form_with_default_heading | services::page_block_service | ニュースレターブロックの描画 | 文言が空のニュースレターブロックが、デフォルトの見出しと、メール欄を持つ /newsletter/subscribe への申込フォームを描画すること | Pass |
| UT-394 | services::page_block_service::tests::preview_error_note_escapes_the_message | services::page_block_service | プレビューエラーノートの安全性 | 不正ペイロードのノートが検証メッセージをエスケープし、運用者自身の URL 内のマークアップがプレビューにマークアップとして届かないこと | Pass |
| UT-395 | services::page_block_service::tests::preview_marked_wraps_blocks_and_marks_hidden | services::page_block_service | プレビューの描画契約 | プレビューでは全ブロックがリスト内インデックスを持つ要素に包まれて描画され、非表示ブロックだけが非表示スタイルと「非表示」バッジを持つこと | Pass |
| UT-406 | services::page_block_service::tests::preview_marks_device_limited_blocks | services::page_block_service | プレビューのデバイスマーキング | プレビューは PC のみブロックをデバイス属性と「PCのみ」バッジで包み、公開描画は属性もバッジも持たないこと | Pass |
| UT-389 | services::page_block_service::tests::product_block_emits_the_embed_placeholder | services::page_block_service | 商品ブロックの展開契約 | 商品ブロックが一括展開用のブログ埋め込みプレースホルダを出力すること | Pass |
| UT-396 | services::page_block_service::tests::render_marked_skips_hidden_blocks | services::page_block_service | 公開描画の非表示規律 | マーク付き公開描画は非表示ブロックの内容を完全に省略し、表示ブロックの内容を保持すること | Pass |
| UT-435 | services::page_block_service::tests::review_excerpt_truncates_on_a_character_boundary | services::page_block_service | レビュー抜粋の切り詰め | 短いコメントはトリムされてそのまま保持され、200文字のコメントは文字単位で数えて120文字＋省略記号に切り詰められ、マルチバイト文字が分割されないこと | Pass |
| UT-390 | services::page_block_service::tests::rich_text_uses_the_body_pipeline | services::page_block_service | リッチテキストの描画 | リッチテキストブロックが共通の Markdown 本文パイプラインを通して描画されること（強調が <strong> になる） | Pass |
| UT-426 | services::page_block_service::tests::the_preview_addresses_children_by_path | services::page_block_service | 子のプレビューアドレッシング | リーフの後に表示の子と非表示の子を持つグループが続くと、プレビューラッパーの data-block-index は 1、1.0、1.1 となり、非表示の子も存在してマークされること | Pass |

### app / services::password

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-209 | services::password::tests::hash_round_trip | verify_password | 正常系・異常系 | 正しいパスワードは検証に成功し、誤ったパスワードと非ハッシュ文字列は失敗すること | Pass |
| UT-210 | services::password::tests::rule_counts_characters_not_bytes | password_rule_error | 境界値 | 12字（日本語＋英数）は可、短い・英字のみ・数字のみは不可、34字は可で66字は不可と、文字数基準で判定されること | Pass |

### app / services::payment_gateway

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-211 | services::payment_gateway::tests::fake_card_session_captures_immediately | FakeGateway（カード） | 正常系 | Fake ではカード決済が即時に captured になり、金額が4,740円であること | Pass |
| UT-212 | services::payment_gateway::tests::fake_creation_failure_is_scriptable | FakeGateway | 異常系 | 失敗を仕込むとセッション作成がエラーになり、解除後は成功すること | Pass |
| UT-213 | services::payment_gateway::tests::fake_konbini_waits_then_captures | FakeGateway（コンビニ） | 状態遷移 | コンビニは authorized で支払期限と案内 URL を持ち、後に captured になること | Pass |
| UT-214 | services::payment_gateway::tests::fake_refund_accumulates_to_full | FakeGateway（返金） | 状態遷移 | 返金が累積して refunded になり、累計が4,740円になること | Pass |

### app / services::point_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-215 | services::point_service::tests::earn_is_percent_of_base_floored | earned_points | 金額計算・境界値 | 10,000円の1%で100、999円で9（切捨て）、5%で500、0・負数・0%では0になること | Pass |
| UT-216 | services::point_service::tests::lines_deduction_allocated_pro_rata | earned_points_for_lines | 金額計算 | 行ごとに按分した結果が477になり、控除が基礎額以上では0になること | Pass |
| UT-217 | services::point_service::tests::lines_mixed_rates_and_exclusion | earned_points_for_lines | 金額計算 | 混合率では509、付与率0の行を除くと69になること | Pass |
| UT-218 | services::point_service::tests::lines_single_rate_matches_order_level | earned_points_for_lines | 金額計算 | 単一率では注文単位の計算と一致すること（100、控除500で95、混合5%で450） | Pass |
| UT-219 | services::point_service::tests::spend_plan_handles_zero_and_empty_lots | plan_spend | 境界値 | 残高0のロットを飛ばして (2, 50) を使い、使用0では空計画、負数は None になること | Pass |
| UT-220 | services::point_service::tests::spend_plan_refuses_when_lots_cannot_cover | plan_spend | 異常系 | ロット合計で賄えない場合は None になること | Pass |
| UT-221 | services::point_service::tests::spend_plan_takes_fifo_across_lots | plan_spend | 正常系 | 有効期限の古い順に (1, 300)、(2, 400) と配分され、全額では3ロットを使うこと | Pass |

### app / services::product_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-222 | services::product_service::tests::merge_caps_at_the_limit | ピン留めマージ | 境界値 | マージ結果が上限の2件に制限されること | Pass |
| UT-223 | services::product_service::tests::merge_puts_pins_first_and_fills_the_rest | ピン留めマージ | 正常系 | ピン留めが先に並び [3, 1, 2, 4] になること | Pass |
| UT-224 | services::product_service::tests::merge_with_no_pins_is_the_automatic_row | ピン留めマージ | 正常系 | ピン留めなしでは自動の並び [7, 8] そのままになること | Pass |

### app / services::review_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-225 | services::review_service::tests::half_step_ratings_pass_and_the_comment_is_optional | レビュー検証 | 正常系 | 4.5 と 0.5 の評価が有効で、コメントは空でもよいこと | Pass |
| UT-226 | services::review_service::tests::missing_rating_reports_and_a_long_comment_still_can | レビュー検証 | 異常系・境界値 | 未選択は「評価を選択してください」、コメント1,000字は可で超過は文字数エラーになること | Pass |
| UT-227 | services::review_service::tests::off_step_and_out_of_range_ratings_get_the_step_message | レビュー検証 | 異常系 | 0.5刻み外と範囲外は刻みを指定するメッセージになり、正しい値は通過すること | Pass |

### app / services::search_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-228 | services::search_service::tests::fullwidth_ascii_becomes_halfwidth | normalize_query_width | 変換 | 全角英数が半角化されること（Ｔシャツ→Tシャツ、１００％→100%） | Pass |
| UT-229 | services::search_service::tests::halfwidth_katakana_becomes_fullwidth | normalize_query_width | 変換 | 半角カタカナが全角化されること（ｽﾃｯｶｰ→ステッカー） | Pass |
| UT-230 | services::search_service::tests::like_wildcards_in_input_are_escaped | normalize_patterns | 検証・サニタイズ | LIKE の % と _ がエスケープされてパターン化されること | Pass |
| UT-231 | services::search_service::tests::patterns_use_the_normalized_width | normalize_patterns / suggest_pattern | 変換 | 正規化後の文字幅でパターンが生成されること | Pass |
| UT-232 | services::search_service::tests::price_range_bounds_parse_and_validate | 価格範囲の解釈 | 正常系・異常系 | 未指定は None、範囲指定は Some、片側の不正と逆転した範囲はエラーフラグが立つこと | Pass |
| UT-233 | services::search_service::tests::sound_marks_merge_into_the_preceding_kana | normalize_query_width | 変換 | 濁点と半濁点が前のカナに結合されること（ガーデン、パン、ヴァ） | Pass |
| UT-234 | services::search_service::tests::suggest_needs_two_characters | suggest_pattern | 境界値 | 1文字は None、前後空白を除去した2文字は Some になること | Pass |
| UT-235 | services::search_service::tests::term_count_is_capped | normalize_patterns | 境界値 | 検索語が5語に頭打ちになること | Pass |
| UT-236 | services::search_service::tests::terms_become_contains_patterns | normalize_patterns | 変換 | 各語が %語% の部分一致パターンになること | Pass |
| UT-237 | services::search_service::tests::unknown_sort_falls_back_to_recommended | parse_sort | 異常系 | 未知のソートは recommended に落ち、price_asc は保持され、未指定は recommended になること | Pass |

### app / services::sitemap_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-490 | services::search_service::tests::suggest_product_maps_card_price_and_badge_rules | services::search_service | サジェスト商品のマッピング | 価格ラベルはカードの規則（セール期間中は通常価格を取り消し線付きで併記したセール価格）に従い、サムネイルは派生画像ヘルパーで解決され、売り切れは在庫追跡・バックオーダー可否・在庫数の規則に従うこと | Pass |
| UT-302 | services::sitemap_service::tests::escapes_all_five_xml_specials | services::sitemap_service | （未記入） | （未記入） | 未実施 |
| UT-365 | services::sitemap_service::tests::page_path_uses_each_types_namespace | services::sitemap_service | 変換 | サイトマップの page_path：layout が landing の slug は /lp/{slug} に、standard は /pages/{slug} に対応付けられること | Pass |
| UT-303 | services::sitemap_service::tests::render_escapes_specials_in_locations | services::sitemap_service | （未記入） | （未記入） | 未実施 |
| UT-304 | services::sitemap_service::tests::render_omits_lastmod_when_absent | services::sitemap_service | （未記入） | （未記入） | 未実施 |
| UT-305 | services::sitemap_service::tests::render_trims_base_slash_and_formats_lastmod | services::sitemap_service | （未記入） | （未記入） | 未実施 |
| UT-306 | services::sitemap_service::tests::robots_disallows_private_surfaces_and_names_sitemap | services::sitemap_service | （未記入） | （未記入） | 未実施 |

### app / services::sns_service

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-238 | services::sns_service::tests::base64url_uses_the_url_safe_alphabet_without_padding | base64url | 変換 | URL 安全な文字でパディングなしになること（空は空、hello は aGVsbG8） | Pass |
| UT-239 | services::sns_service::tests::pkce_challenge_matches_the_rfc_7636_vector | pkce_challenge | 検証・標準準拠 | RFC 7636 のテストベクトルと一致すること | Pass |
| UT-240 | services::sns_service::tests::url_encode_keeps_unreserved_and_escapes_the_rest | url_encode | 変換 | 予約文字はエスケープされ、非予約文字は保持されること | Pass |

### app / services::stripe_client

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-241 | services::stripe_client::tests::konbini_intent_carries_voucher_details | Stripe 支払オブジェクト変換（コンビニ） | 変換 | requires_action になり、案内 URL と支払期限が付き、captured_at はないこと | Pass |
| UT-242 | services::stripe_client::tests::refunded_total_comes_from_the_charge | Stripe 支払オブジェクト変換 | 金額計算 | 返金累計がチャージ由来の3,530円になること | Pass |
| UT-243 | services::stripe_client::tests::session_form_charges_plain_yen_never_minor_units | Stripe セッション作成フォーム | 金額計算・検証 | unit_amount が 3530（円のまま、×100しない）、currency が jpy、card 指定、success_url に {CHECKOUT_SESSION_ID}、client_reference_id とメタデータに注文番号が入ること | Pass |
| UT-244 | services::stripe_client::tests::succeeded_intent_translates_with_charge_truth | Stripe 支払オブジェクト変換 | 変換 | id が pi_123、succeeded、3,530円、JPY、返金0、captured_at あり、セッションが cs_123 であること | Pass |

### app / services::totp

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-245 | services::totp::tests::base32_matches_rfc4648_vectors | base32_encode | 検証・標準準拠 | RFC 4648 のベクトルと一致すること（f→MY、foobar→MZXW6YTBOI、数字列も一致） | Pass |
| UT-246 | services::totp::tests::base32_round_trips_and_tolerates_paste_noise | base32_decode | 変換・異常系 | 往復で復元でき、小文字・空白・パディングを許容し、不正文字（! と 1）は None になること | Pass |
| UT-247 | services::totp::tests::generated_secrets_are_160_bit_base32 | generate_secret | 検証 | 32文字（160bit）で復号すると20バイトになり、生成ごとに異なること | Pass |
| UT-248 | services::totp::tests::otpauth_uri_encodes_the_account | otpauth URI 生成 | 変換 | アカウントが URL エンコードされ、issuer、algorithm、digits、period を含むこと | Pass |
| UT-249 | services::totp::tests::qr_svg_renders | QR SVG 生成 | 正常系 | SVG 文字列が生成されること | Pass |
| UT-250 | services::totp::tests::recovery_codes_normalise_and_validate | リカバリーコード | 変換・異常系 | 11文字形式で、正規化により小文字入力を受理し、6桁と不正文字は None、生成数が RECOVERY_CODE_COUNT であること | Pass |
| UT-251 | services::totp::tests::rfc6238_sha1_vectors_truncated_to_six_digits | code_at / verify（TOTP） | 検証・標準準拠 | RFC 6238 の SHA1 ベクトルを6桁に切り詰めた値と一致し、verify も成功すること | Pass |
| UT-252 | services::totp::tests::verify_accepts_neighbouring_steps_only | verify（TOTP） | 境界値 | 前後1ステップは受理し、それ以外（+31秒、+61秒、桁数違い、非数字、+3600秒）は拒否すること | Pass |
| UT-253 | services::totp::tests::verify_step_reports_the_matched_counter | verify_step | 変換 | 一致したカウンタを返し（59秒と89秒で1）、範囲外と非数字は None になること | Pass |

### app / session

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-254 | session::tests::constant_time_compare | constant_time_eq | 検証 | 同値は true、1字違いと長さ違いは false、空同士は true になること | Pass |
| UT-255 | session::tests::credential_fingerprint_depends_on_every_field | derive_credential_fingerprint | 検証 | ハッシュ・メール・シークレットのいずれの変更でも指紋が変わり、字段境界を跨ぐ同一化がなく、同入力では同一になること | Pass |

### app / util::asset_fingerprint

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-256 | util::asset_fingerprint::tests::fingerprint_changes_when_contents_or_files_change | fingerprint_of | 検証 | 内容とファイル集合の変更で指紋が変わること | Pass |
| UT-257 | util::asset_fingerprint::tests::fingerprint_is_sixteen_lowercase_hex_characters | fingerprint_of | 検証 | 16桁の小文字16進文字列であること | Pass |
| UT-258 | util::asset_fingerprint::tests::fingerprint_is_stable_for_identical_contents | fingerprint_of | 冪等性 | 同内容なら別ディレクトリでも同一の指紋になること | Pass |

### app / util::csv_transfer

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-259 | util::csv_transfer::tests::decodes_shift_jis | decode_bytes | 変換 | Shift_JIS のバイト列が「商品名、価格」に復号されること | Pass |
| UT-260 | util::csv_transfer::tests::decodes_utf8_with_and_without_bom | decode_bytes | 変換 | BOM の有無にかかわらず UTF-8 が復号されること | Pass |
| UT-261 | util::csv_transfer::tests::formula_leading_cells_are_quoted | escape_formula | 検証・CSVインジェクション対策 | =、+、-、@ で始まるセルに ' が前置され、通常文字列・空・途中の = は不変であること | Pass |
| UT-262 | util::csv_transfer::tests::parses_quoted_commas_and_embedded_newlines | CSV 読み取り | 変換 | 引用内のカンマと改行が1セルとして解釈され、行番号が2になること | Pass |
| UT-263 | util::csv_transfer::tests::rejects_a_mismatched_header | CSV 読み取り | 異常系 | ヘッダ不一致は1行目のエラーになること | Pass |
| UT-264 | util::csv_transfer::tests::write_csv_quotes_formula_cells | CSV 書き出し | 検証 | 書き出し時も数式セルが引用されること | Pass |
| UT-265 | util::csv_transfer::tests::writes_bom_and_round_trips | CSV 書き出し・読み取り | 変換 | BOM 付きで書き出され、読み戻しで値が往復すること | Pass |

### app / util::custom_css

| Test ID | Test name (full path) | Target | Viewpoint | Expected result | Result |
|---|---|---|---|---|---|
| UT-407 | util::custom_css::tests::breakout_sequences_are_neutralised_in_any_case | util::custom_css | カスタム CSS のブレイクアウト無効化 | 小文字・大文字・空白入りの style 終了シーケンスはすべてエスケープされ値が style 要素を閉じられなくなり、CSS の残りは無変更であること | Pass |
| UT-408 | util::custom_css::tests::plain_css_passes_through | util::custom_css | カスタム CSS のパススルー | 波括弧・子セレクタ・style 属性セレクタを含む通常の CSS がバイト同一で返されること | Pass |
| UT-409 | util::custom_css::tests::style_word_without_close_tag_is_untouched | util::custom_css | カスタム CSS の誤検知ガード | 単なる style という語と開始 style タグは無変更で通り、終了シーケンスだけが無効化されること | Pass |

### app / util::hmac_util

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-343 | util::hmac_util::tests::non_ascii_signature_is_refused_not_panicked_on | hex_decode / verify_hmac_sha256_hex | 検証／堅牢性 | 偶数バイト長の非 ASCII 署名が、パニックせずに拒否される（デコードエラー／false）こと | Pass |
| UT-266 | util::hmac_util::tests::parts_concatenate_in_order | hmac_sha256_hex | 変換 | 分割した入力が連結順どおりに全体の HMAC と一致すること | Pass |
| UT-267 | util::hmac_util::tests::rfc4231_test_case_1 | hmac_sha256_hex | 検証・標準準拠 | RFC 4231 テストケース1の既知値と一致すること | Pass |
| UT-268 | util::hmac_util::tests::verify_accepts_only_the_exact_bytes | verify_hmac_sha256_hex | 検証 | 正しい署名のみ true で、再エンコード、別キー、非 hex、空はすべて false になること | Pass |

### app / util::html_sanitize

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-269 | util::html_sanitize::tests::event_handler_attributes_are_stripped | HTML サニタイズ | 検証・サニタイズ | onclick 属性が除去され、本文は保持されること | Pass |
| UT-270 | util::html_sanitize::tests::form_is_unwrapped | HTML サニタイズ | 変換 | form タグが外され、中身は保持されること | Pass |
| UT-271 | util::html_sanitize::tests::https_link_survives | HTML サニタイズ | 正常系 | https リンクが保持されること | Pass |
| UT-272 | util::html_sanitize::tests::javascript_href_is_neutralised | HTML サニタイズ | 異常系 | javascript: リンクが無効化され、リンク文字は保持されること | Pass |
| UT-273 | util::html_sanitize::tests::meta_refresh_is_stripped | HTML サニタイズ | 異常系 | meta refresh が除去され、本文は保持されること | Pass |
| UT-274 | util::html_sanitize::tests::scanner_accepts_allowed_destinations | find_invalid_url_html | 正常系 | 許可先のみの文書では None になること | Pass |
| UT-275 | util::html_sanitize::tests::scanner_ignores_lookalike_attributes | find_invalid_url_html | 異常系 | 類似した属性名には反応しないこと | Pass |
| UT-276 | util::html_sanitize::tests::scanner_names_a_javascript_href | find_invalid_url_html | 異常系 | 違反した URL（javascript:alert(1)）をそのまま返すこと | Pass |
| UT-277 | util::html_sanitize::tests::scanner_names_a_scheme_relative_href | find_invalid_url_html | 異常系 | スキーム相対 URL（//evil.example/x）をそのまま返すこと | Pass |
| UT-278 | util::html_sanitize::tests::scheme_relative_href_does_not_survive | HTML サニタイズ | 異常系 | //evil.example が出力に残らないこと | Pass |
| UT-279 | util::html_sanitize::tests::script_tag_and_its_code_are_gone | HTML サニタイズ | 異常系 | script タグと中身が除去され、<p>本文</p> は保持されること | Pass |
| UT-280 | util::html_sanitize::tests::style_with_url_is_dropped_whole | HTML サニタイズ | 異常系 | url() を含む style は丸ごと除去され、本文は保持されること | Pass |
| UT-281 | util::html_sanitize::tests::styled_div_keeps_class_and_style | HTML サニタイズ | 正常系 | class と安全な style は保持されること | Pass |
| UT-282 | util::html_sanitize::tests::table_and_colspan_survive | HTML サニタイズ | 正常系 | table と colspan が保持されること | Pass |
| UT-283 | util::html_sanitize::tests::uploaded_image_path_survives | HTML サニタイズ | 正常系 | uploads 画像の src と alt が保持されること | Pass |

### app / util::image_paths

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-284 | util::image_paths::tests::non_derivable_paths_pass_through | thumb_path / medium_path | 異常系 | GIF、uploads 外、拡張子なしのパスは素通しされること | Pass |
| UT-285 | util::image_paths::tests::upload_paths_map_to_derivatives | thumb_path / medium_path | 変換 | _thumb と _medium の派生パスが生成され、png と webp は _thumb.webp に、大文字拡張子も正規化されること | Pass |

### app / util::markdown

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-286 | util::markdown::tests::allowlist_accepts_the_documented_shapes | url_allowed | 正常系 | https、http、mailto、サイト内パス、#、空が許可されること | Pass |
| UT-287 | util::markdown::tests::allowlist_refuses_script_and_smuggled_schemes | url_allowed | 異常系 | javascript（大文字混在とタブ混入）、data、//、相対パスが拒否されること | Pass |
| UT-288 | util::markdown::tests::disallowed_link_is_neutralised_at_render | Markdown レンダリング | 異常系 | 危険なリンクはレンダリング時に無効化され、リンク文字は残ること | Pass |
| UT-289 | util::markdown::tests::find_invalid_url_names_the_offender | find_invalid_url | 異常系 | 違反した URL を特定でき、正常なリンクのみでは None になること | Pass |
| UT-290 | util::markdown::tests::headings_lists_and_links_render | Markdown レンダリング | 変換 | 見出し、リスト、リンクが HTML 化されること | Pass |
| UT-291 | util::markdown::tests::raw_html_renders_as_text | Markdown レンダリング | 検証・サニタイズ | 生 HTML はエスケープされ、スクリプトとして実行されないこと | Pass |

### app / util::shortcode

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-491 | util::image_paths::tests::srcset_lists_both_derivatives_with_their_caps | util::image_paths | レスポンシブ srcset の構築 | アップロードしたラスター画像のパスは thumb と medium の両派生を設定上限を幅記述子として列挙し、アップロード外・GIF・空パスは None を返すこと | Pass |
| UT-348 | util::shortcode::tests::malformed_tokens_stay_literal | util::shortcode | ショートコード文法の厳密性 | 空の数字、英字、内側の空白、閉じ括弧が1つだけ、複数形の種別ワード、オーバーフローする数値、非 ASCII の種別ワードといったすべての不正な形状は、mark_embeds と strip_shortcodes を変更されずリテラルテキストとして通過すること | Pass |
| UT-349 | util::shortcode::tests::marks_duplicates_and_adjacent_tokens | util::shortcode | 重複・隣接トークンのマーキング | 同じ商品トークンを2つ連続させ、テキストの後に別の商品トークンを置いた場合、各出現がその場でそれぞれのプレースホルダコメントになること | Pass |
| UT-350 | util::shortcode::tests::marks_product_and_category_tokens | util::shortcode | 両種別トークンのマーキング | 日本語テキストの間に商品トークンとカテゴリトークンを1つずつ含む HTML テキストで、両トークンがプレースホルダコメントになり、周囲のテキストは変更されないこと | Pass |
| UT-351 | util::shortcode::tests::plain_text_passes_through_unchanged | util::shortcode | トークンを含まないテキストは書き換えられない | 括弧と URL を含むがショートコードを含まない HTML 段落では、mark_embeds は入力をそのまま返し、embed_refs は何も見つけないこと | Pass |
| UT-352 | util::shortcode::tests::refs_are_distinct_in_first_appearance_order | util::shortcode | 展開の買い物リスト（初出順・重複なし） | カテゴリトークンと商品トークンを繰り返し含むマーキング済み HTML で、embed_refs は各種別・ID の組を初出順に1回だけ返すこと | Pass |
| UT-353 | util::shortcode::tests::strip_placeholders_removes_every_occurrence | util::shortcode | プレースホルダの除去（展開の失敗時の姿勢） | 同じプレースホルダを2回含むマーキング済み HTML で、すべての出現が除去され、周囲のテキストは変更されないこと | Pass |
| UT-354 | util::shortcode::tests::strip_removes_wellformed_tokens_only | util::shortcode | 抜粋の除去は整形済みトークンのみが対象 | 整形済みの商品トークンと不正なトークンを1つずつ含むテキストで、整形済みトークンは除去され、不正なトークンはリテラルとして残ること | Pass |

### app / util::xml

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-344 | util::xml::tests::escapes_all_five_xml_specials | escape_xml | 変換 | 5つの XML 特殊文字（&、<、>、ダブルクォート、シングルクォート）すべてが実体形式に置換されること | Pass |
| UT-345 | util::xml::tests::leaves_plain_text_untouched | escape_xml | 変換 | 特殊文字を含まないテキストは変更されずに返されること | Pass |

### app / validation

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-292 | validation::tests::email_shape_is_the_strict_rule_everywhere | is_valid_email | 検証 | 正常な形式は可、ドメイン不完全、@ の欠落と重複、空白入りは不可であること | Pass |
| UT-293 | validation::tests::katakana_names | is_katakana | 検証 | 全角カタカナは可、ひらがなと空は不可であること | Pass |
| UT-294 | validation::tests::link_url_rule_is_the_strict_section_7_shape | link_url_allowed | 検証 | サイト内、https、# は可、空、http、//、javascript、data、空白入り、タブ混入は不可であること | Pass |
| UT-295 | validation::tests::phone_accepts_ten_or_eleven_digits | phone_digits | 変換・境界値 | ハイフンを除去して10桁と11桁を受理し、英字混入と短すぎる番号は None になること | Pass |
| UT-296 | validation::tests::postal_code_accepts_hyphens_only_as_separators | postal_code_digits | 変換・異常系 | 7桁と3-4ハイフン形式を受理し、英字、空白、桁不足、空は None になること | Pass |
| UT-297 | validation::tests::slug_shape_is_the_url_safe_subset | is_valid_slug | 検証・境界値 | 小文字英数とハイフンが可、空、大文字、両端ハイフン、日本語、空白、51字は不可であること | Pass |

### app / views::admin::block_editor

| Test ID | Test name (full path) | Target | Viewpoint | Expected result | Result |
|---|---|---|---|---|---|
| UT-397 | views::admin::block_editor::tests::fieldset_renders_a_compact_row_with_hint | views::admin::block_editor | エディタのレール行契約 | ブロックの fieldset がコンパクトなレール行（開くボタン、ブロック自身の語を持つヒント span、ドリルインのアクション行）を描画し、ブロック追加用テンプレートも同じ行形状を持つこと | Pass |
| UT-398 | views::admin::block_editor::tests::hint_uses_each_types_own_words | views::admin::block_editor | レールヒントの導出 | 各種別のレールヒントがその種別自身の語から導かれること： FAQ のペア数、スペーサーのスタイルラベル、名前のない商品のフォールバック ID、HTML ブロックのタグ除去テキスト、テキストブロックのマーカー除去済み先頭行 | Pass |
| UT-436 | views::admin::block_editor::tests::html_fieldset_renders_the_code_editing_hooks | views::admin::block_editor | 描画される編集画面マークアップ：html フィールドセットがコード編集の契約一式（ワイドモード切替、20,000文字上限のコード欄テキストエリア、ガター、文字数表示）を備えること | ページ/記事エディタとテンプレートエディタの両方の HTML に、コードを広く編集ラベルを持つ data-pb-code-toggle、textarea[data-code-field][data-code-max="20000"]、data-code-gutter、data-code-count が含まれること | Pass |
| UT-410 | views::admin::block_editor::tests::new_types_render_their_editor_fields | views::admin::block_editor | 新種別のエディタフィールド | 各種別の fieldset が自身の入力を描画すること： 画像とキャプションのスライド行、featured product のピッカー、カラム行、追加ボタン付きカテゴリ行 | Pass |
| UT-437 | views::admin::block_editor::tests::only_the_html_block_carries_code_hooks | views::admin::block_editor | スコープガード：html 以外のブロックはコード編集フックを持たないこと | hero フィールドセットに data-pb-code-toggle も data-code-field も含まれないこと（このモードがプレーンなテキストエリア扱いのフィールドに漏れない） | Pass |

### app / views::storefront::blog_embed

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-355 | views::storefront::blog_embed::tests::backorderable_zero_stock_still_adds | views::storefront::blog_embed | 埋め込みの購入可否（バックオーダー可能な在庫切れ） | 在庫 0 でバックオーダーが許可された在庫管理対象の商品では、アクションは Add になること（カタログカードが「入荷次第発送」として販売する） | Pass |
| UT-356 | views::storefront::blog_embed::tests::simple_in_stock_product_adds_directly | views::storefront::blog_embed | 埋め込みの購入可否（単純なケース） | 在庫のある単一バリエーションの在庫管理対象商品では、アクションは Add（直接カートに入れるフォーム）になること | Pass |
| UT-357 | views::storefront::blog_embed::tests::sold_out_beats_variants | views::storefront::blog_embed | 埋め込みの購入可否（売り切れの優先） | 在庫 0・在庫管理対象・バックオーダー不可の複数バリエーション商品では、アクションは Detail ではなく SoldOut になること（カタログカード自体の優先順位） | Pass |
| UT-358 | views::storefront::blog_embed::tests::untracked_zero_stock_still_adds | views::storefront::blog_embed | 埋め込みの購入可否（在庫管理対象外） | 在庫管理がオフで在庫 0 の商品では、アクションは Add になること（在庫管理対象外の商品が売り切れと読まれることは決してない） | Pass |
| UT-359 | views::storefront::blog_embed::tests::variant_product_links_to_detail | views::storefront::blog_embed | 埋め込みの購入可否（バリエーションは顧客の代わりに選ばない） | 在庫のある複数バリエーション商品では、アクションは Detail（商品ページへのリンク、直接追加なし）になること | Pass |

### configuration / config

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-298 | config::tests::parses_each_unit | parse_ttl | 変換 | 45s、30m、8h、14d がそれぞれ秒数に変換されること | Pass |
| UT-299 | config::tests::rejects_anything_else | parse_ttl | 異常系 | 空、単位なし、未知の単位、0、負数、小数はすべて None になること | Pass |

### app / tools

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-369 | tools::tests::every_tool_carries_a_description_and_schemas | tools | 共有 mcp-defs 一覧の全ツール | 各ツールが空でない説明、オブジェクトをルートとする入力スキーマ、出力スキーマを持つこと | Pass |
| UT-370 | tools::tests::listing_has_the_thirteen_tools_in_router_order | tools | 共有一覧のツール名（一覧順） | ちょうど 13 個のツール名が HTTP ルーターの宣言順に並ぶこと | Pass |

### app / proxy

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-371 | proxy::tests::a_dead_upstream_answers_a_clean_error | proxy | 接続を拒否されるエンドポイント（解放直後のポート）へのツール呼び出しのプロキシ | 上流に到達できない旨のクリーンな内部エラーが返り、パニックもハングもしないこと | Pass |
| UT-372 | proxy::tests::carries_an_error_through_with_its_code_and_message | proxy | 上流の JSON-RPC エラーボディ（コード -32001 とそのメッセージ） | エラーが同じコードとメッセージのまま伝搬すること | Pass |
| UT-373 | proxy::tests::picks_the_matching_message_out_of_an_event_stream | proxy | 2 件のレスポンスメッセージ（id 7 と 9）を含むイベントストリームで id 9 を要求した場合 | id 9 のメッセージの結果が返されること | Pass |
| UT-374 | proxy::tests::proxies_a_call_and_forwards_the_api_key | proxy | API キーを設定し、スタブ HTTP 上流へプロキシするツール呼び出し | 上流の結果が構造化コンテンツを保ったまま返り、スタブがツール名と転送された Bearer キーを受信すること | Pass |
| UT-375 | proxy::tests::reads_a_json_result_with_its_structured_content | proxy | structuredContent を含む JSON 結果エンベロープ | 構造化コンテンツが保持されたまま結果が読み戻されること | Pass |
| UT-376 | proxy::tests::rejects_a_body_that_is_not_json_rpc | proxy | JSON-RPC レスポンスでないボディ（HTML ページ、result も error も持たないエンベロープ） | 両方とも読み取り不能として拒否されること | Pass |

### app / tests

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-377 | tests::an_empty_environment_defaults_to_the_live_store_anonymously | tests | 値を何も与えずに構築したアダプター設定 | エンドポイントが本番ストアをデフォルトとし、API キーは未設定になること | Pass |
| UT-378 | tests::configured_values_win_and_blank_values_count_as_unset | tests | 設定済みの値、次に空白の値から構築したアダプター設定 | 設定済みの値が優先され、空白の値は未設定として扱われデフォルトに戻ること | Pass |

### app / models::variant

| 試験ID | テスト名（フルパス） | 対象（関数・対象） | 試験観点 | 期待結果 | 結果 |
|---|---|---|---|---|---|
| UT-300 | app/src/models/variant.rs - models::variant::cartesian (line 119) | cartesian（doc テスト） | 変換・doc例 | doc コメントの例どおり、軸ごとの直積が [[1, 3], [2, 3]] になり、空の軸リストでは空の組合せ1つになること | Pass |
| UT-301 | app/src/models/variant.rs - models::variant::signature_for (line 98) | signature_for（doc テスト） | 変換・doc例 | doc コメントの例どおり、[3, 7] は "3-7"、空は "" になること | Pass |

### app / models::member_rank

| Test ID | Test name (full path) | Target | Viewpoint | Expected result | Result |
|---|---|---|---|---|---|
| UT-438 | models::member_rank::tests::spend_below_bronze_is_no_rank | models::member_rank | 最初のしきい値未満でのランク導出 | ブロンズのしきい値未満の累計購入金額（0を含む）はランクなしになること | Pass |
| UT-439 | models::member_rank::tests::spend_on_a_threshold_earns_the_tier | models::member_rank | ランク境界ルール | しきい値ちょうどの累計購入金額でそのランクになり、1円下では1つ下のランクにとどまること | Pass |
| UT-440 | models::member_rank::tests::tier_rates_default_to_none | models::member_rank | ランク別付与率のデフォルト不活性 | フォールバックのランク設定では全ランクの付与率が None になり、注文時の付与は従来どおり店舗レートにフォールスルーすること | Pass |
| UT-441 | models::member_rank::tests::next_tier_reports_the_remaining_spend | models::member_rank | 次ランク計算 | 次ランクは次のランク名と、そのしきい値までの残額（円）を正確に返し、最上位ランクには次ランクがないこと | Pass |
| UT-442 | models::member_rank::tests::progress_is_a_clamped_share_of_the_span | models::member_rank | 進捗バーの割合 | 進捗は現在のランク区間のうち消化した割合で、0〜100にクランプされ、最上位ランクでは100になること | Pass |

### app / services::admin::shop_settings_service

| Test ID | Test name (full path) | Target | Viewpoint | Expected result | Result |
|---|---|---|---|---|---|
| UT-443 | services::admin::shop_settings_service::tests::ranks_defaults_validate_and_carry_no_tier_rates | services::admin::shop_settings_service | ランクフォームのデフォルト | 保存済みデフォルト（10,000円／50,000円／100,000円、付与率は空欄）が検証を通り、全ランクの付与率が None の行を生成すること | Pass |
| UT-444 | services::admin::shop_settings_service::tests::ranks_reject_non_increasing_thresholds | services::admin::shop_settings_service | ランクしきい値の順序 | シルバーをブロンズと同額にするとシルバーのフィールドでエラーになり、ゴールドをシルバーと同額にするとゴールドのフィールドでエラーになること（すべての金額がちょうど1つのランクに対応する） | Pass |
| UT-445 | services::admin::shop_settings_service::tests::ranks_parse_typed_percents_and_refuse_out_of_range | services::admin::shop_settings_service | ランク付与率としきい値の範囲 | 入力した付与率2/3/4が Some(2)/Some(3)/Some(4) にパースされ、付与率101としきい値0はそれぞれ自身のフィールドのエラーになること | Pass |

### app / services::product_service

| Test ID | Test name (full path) | Target | Viewpoint | Expected result | Result |
|---|---|---|---|---|---|
| UT-446 | services::product_service::tests::related_chain_prefers_also_bought_then_category_then_newest | services::product_service | おすすめレールの出典優先順位 | 組み立てたレールは「一緒に買われている商品」、同カテゴリ、新着の順に並び、各商品は出典をまたいで最大1回だけ現れること | Pass |
| UT-447 | services::product_service::tests::related_chain_drops_the_viewed_product_and_caps | services::product_service | おすすめレールの自己除外と上限 | 新着の出典に含まれる閲覧中の商品が除外され、レールは RELATED_LIMIT（4）で頭打ちになること | Pass |

### app / services::feed_service

| Test ID | Test name (full path) | Target | Viewpoint | Expected result | Result |
|---|---|---|---|---|---|
| UT-448 | services::feed_service::tests::plain_text_keeps_angle_brackets_and_collapses_whitespace | services::feed_service | フィード説明文の平文化 | 説明文は平文として扱い、山括弧はタグではなく文字としてそのまま通し、空白の連続が単一スペースに畳まれ、空・プレーンな入力はそのまま通ること | Pass |
| UT-449 | services::feed_service::tests::plain_text_caps_at_the_max | services::feed_service | フィード説明文の上限 | FEED_DESCRIPTION_MAX_CHARS（1000）より長い説明文が文字数でちょうど上限に切り詰められること | Pass |
| UT-450 | services::feed_service::tests::availability_follows_the_storefront_sold_out_rule | services::feed_service | フィード在庫ステータスの対応付け | 在庫追跡ありで在庫0かつバックオーダー不可の場合は out_of_stock、在庫あり・バックオーダー可・在庫追跡なしは in_stock になること | Pass |
| UT-451 | services::feed_service::tests::render_item_escapes_every_value | services::feed_service | フィード項目のXMLエスケープ | タイトル・説明文・ブランド内のアンパサンドと山括弧がエスケープされ、価格は `1980 JPY` と描画され、画像がない場合は image_link 自体が省略されること | Pass |
| UT-452 | services::cart_service::tests::gift_wrapping_fee_follows_the_choice_and_the_settings | services::cart_service | 合計におけるギフト包装料 | 設定した包装料が220円の場合、包装を選ぶと `gift_fee_yen` と総合計に反映され、未選択・空カート・包装料未設定の場合はすべて0円になること | Pass |
| UT-453 | models::gift::tests::default_gift_is_the_validated_none_choice | models::gift | ValidGift のデフォルト | `ValidGift::default()` が未入力フォームの検証結果（のし `none`／ラベル なし）と等しく、ギフトなしの注文が orders の CHECK を通る行を保存し、`any()` が false になること | Pass |
| UT-454 | services::recently_viewed_service::tests::push_viewed_puts_the_newest_first | services::recently_viewed_service | チェック履歴の並び順 | 記録した閲覧がセッション履歴の先頭に入り、連続した閲覧が新しい順に積み上がること | Pass |
| UT-455 | services::recently_viewed_service::tests::push_viewed_revisit_moves_to_the_front_without_duplicating | services::recently_viewed_service | チェック履歴の再訪 | 商品を再訪するとその項目が先頭へ移動し、重複しないこと | Pass |
| UT-456 | services::recently_viewed_service::tests::push_viewed_caps_the_history_at_the_limit | services::recently_viewed_service | チェック履歴の上限 | 履歴は最大12件のIDを保持し、上限到達後に新しい閲覧が来ると最古の項目が落ちること | Pass |
| UT-468 | services::theme_service::tests::bodies_respect_the_caps | services::theme_service | 保存上限（§6.4） | 200,000文字を超えるファイル本文は拒否され、50,000文字を超えるスキーマ本文は拒否されること | Pass |
| UT-469 | services::theme_service::tests::escaping_neutralises_script_breakout | services::theme_service | スクリプト脱出の無害化（§A.5） | 埋め込みJSONからリテラルの閉じスクリプトタグとアンパサンドがすべて除去され、エスケープ後のテキストも同一の値に復元できること——敵対的なカタログ文字列がデータブロックから脱出できないこと | Pass |
| UT-476 | services::theme_service::tests::merged_settings_fill_defaults_and_drop_unknowns | services::theme_service | 設定マージ（§9.1） | 保存値がスキーマのデフォルトに重なり、未知のキーは破棄され、フィールド検証に失敗した保存値はデフォルトに劣化すること——ブラウザは常時、完全で有効な設定一式を受け取ること | Pass |
| UT-470 | services::theme_service::tests::page_bodies_need_the_injection_points | services::theme_service | ページの注入ポイント（§6.4） | </head> または </body> を欠くページ本文は保存時に拒否され、完全なドキュメントは通ること | Pass |
| UT-471 | services::theme_service::tests::paths_classify_by_the_grammar | services::theme_service | パス文法（§6.4） | 4つのページスロット、小文字名の assets/<name>.css と assets/<name>.js、settings_schema.json がそれぞれの種別に分類されること | Pass |
| UT-472 | services::theme_service::tests::paths_outside_the_grammar_are_refused | services::theme_service | パス文法の拒否（§6.4） | チェックアウトページ、トラバーサル、先行スラッシュ、大文字名、他の拡張子・他のディレクトリはすべて拒否されること——テーマが予期しないコンテンツタイプで配信されるファイルを作れないこと | Pass |
| UT-473 | services::theme_service::tests::render_injects_in_the_specified_order | services::theme_service | 注入順序（§5.3／§A.5） | CSSリンクと設定スクリプトが </head> の前に、</body> の前にはデータブロック・SDK・テーマスクリプトの順に入り、それぞれ版付きアセットURLを持つこと | Pass |
| UT-474 | services::theme_service::tests::render_without_the_page_file_is_none | services::theme_service | スロット別フォールバック（D2） | テーマにページファイルがないスロットのレンダリングは None を返し、呼び出し側がコンパイル済みページを配信すること | Pass |
| UT-475 | services::theme_service::tests::schema_bodies_must_be_json | services::theme_service | スキーマのJSON妥当性（§6.4） | スキーマファイルの本文はJSONとして解釈できなければならず、平文は拒否されること | Pass |
| UT-477 | services::theme_service::tests::schema_validation_refuses_bad_defaults | services::theme_service | スキーマ検証（§9.1） | #RRGGBB でない色デフォルト、選択肢外の select デフォルト、ステップ外の range デフォルト、未知のタイプ、重複した id はそれぞれ拒否されること | Pass |
| UT-457 | models::shop_settings::theme_tests::default_preset_emits_nothing | models::shop_settings | テーマプリセットのデフォルト不活性 | デフォルトプリセットとデフォルトのノブでは上書きCSSが一切出力されず、ストアフロントがプリセット導入前とバイト単位で同一に描画されること | Pass |
| UT-458 | models::shop_settings::theme_tests::each_preset_emits_its_scoped_stylesheet | models::shop_settings | テーマプリセットの出力 | bold/minimal/soft の各プリセットが、その特徴となるアクセント変数と `[data-theme-preset]` スコープのルールを出力すること | Pass |
| UT-459 | models::shop_settings::theme_tests::an_unknown_preset_degrades_to_no_output | models::shop_settings | テーマプリセットの未知キー | 未知の（悪意ある）保存済みプリセットキーは何も出力せず、`theme_preset_css` が None を返し、組み込みの見た目に劣化して出力にはならないこと | Pass |
| UT-460 | models::shop_settings::theme_tests::knobs_are_emitted_after_the_preset_so_they_win | models::shop_settings | テーマプリセットの優先順位 | プリセット bold にノブのアクセントを設定した場合、出力CSSでノブの `--accent` 宣言がプリセットの後ろに来て、ノブが勝つこと | Pass |
| UT-479 | models::shop_settings::theme_tests::base_colour_knobs_emit_only_when_set | models::shop_settings | ベースカラーノブの出力 | ノブ未設定では上書きCSSは空になり、設定した各ノブはプリセットCSSの後ろにカスタムプロパティを出力してノブが勝ち、#RRGGBB でない値は出力しないこと | Pass |
<!-- INVENTORY:END -->

## 実施記録

`run` のたびに1行追加される。

| 実施日 | 対象件数 | 合格 | 不合格 | 備考 |
|---|---|---|---|---|
<!-- EXECUTION:BEGIN -->
| 2026-11-22 | 301 | 301 | 0 | 全件実施 |
| 2026-11-22 | 301 | 296 | 1 | 要確認: listed=301 executed=297 |
| 2026-11-28 | 324 | 324 | 0 | 全件実施 |
| 2026-11-28 | 329 | 329 | 0 | 全件実施 |
| 2026-11-28 | 378 | 378 | 0 | 全件実施 |
| 2026-11-29 | 390 | 390 | 0 | 全件実施 |
| 2026-11-29 | 396 | 381 | 1 | 要確認: listed=396 executed=382 |
| 2026-11-29 | 396 | 381 | 1 | 要確認: listed=396 executed=382 |
| 2026-11-29 | 396 | 396 | 0 | 全件実施 |
| 2026-11-29 | 398 | 398 | 0 | 全件実施 |
| 2026-11-29 | 398 | 398 | 0 | 全件実施 |
| 2026-11-29 | 408 | 408 | 0 | 全件実施 |
| 2026-11-29 | 424 | 424 | 0 | 全件実施 |
| 2026-11-29 | 433 | 433 | 0 | 全件実施 |
| 2026-11-30 | 435 | 435 | 0 | 全件実施 |
| 2026-11-30 | 435 | 435 | 0 | 全件実施 |
<!-- EXECUTION:END -->
