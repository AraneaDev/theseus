# Changelog

## [2.2.3](https://github.com/AraneaDev/theseus/compare/v2.2.2...v2.2.3) (2026-12-25)


### Bug Fixes

* show readable records and give the help window room ([#61](https://github.com/AraneaDev/theseus/issues/61)) ([3ae0169](https://github.com/AraneaDev/theseus/commit/3ae0169b0401ad09273c85a6ffc0b3508f36eac5))

## [2.2.2](https://github.com/AraneaDev/theseus/compare/v2.2.1...v2.2.2) (2026-12-25)


### Bug Fixes

* take the colours from the shared AraneaDev UI kit ([#58](https://github.com/AraneaDev/theseus/issues/58)) ([e4b6c5a](https://github.com/AraneaDev/theseus/commit/e4b6c5acac65dbd835a0cd09214efbe0b0f0e012))

## [2.2.1](https://github.com/AraneaDev/theseus/compare/v2.2.0...v2.2.1) (2026-12-24)


### Bug Fixes

* **services:** wait for a macOS service that is still starting ([#56](https://github.com/AraneaDev/theseus/issues/56)) ([801956e](https://github.com/AraneaDev/theseus/commit/801956ebc629c468fc7c7bc0c05611eb89978836))

## [2.2.0](https://github.com/AraneaDev/theseus/compare/v2.1.1...v2.2.0) (2026-12-24)


### Features

* **tui:** lay out the workbench in the house style ([#53](https://github.com/AraneaDev/theseus/issues/53)) ([29bcfe7](https://github.com/AraneaDev/theseus/commit/29bcfe719dfa9f45686c7a321d04855a98e1b5d8))

## [2.1.1](https://github.com/AraneaDev/theseus/compare/v2.1.0...v2.1.1) (2026-12-16)


### Bug Fixes

* wait for pending Windows service removal and ship tested CLI archives ([#51](https://github.com/AraneaDev/theseus/issues/51)) ([90fe0a4](https://github.com/AraneaDev/theseus/commit/90fe0a4d6898d6e412f34745ab9d492fa7651c04))

## [2.1.0](https://github.com/AraneaDev/theseus/compare/v2.0.1...v2.1.0) (2026-12-13)


### Features

* **tui:** adopt the Knossos palette and keep tabs and help accessible on small screens ([#44](https://github.com/AraneaDev/theseus/issues/44)) ([20a217d](https://github.com/AraneaDev/theseus/commit/20a217d4bc7507f6d2bd1153ad31b61ee891f608))

## [2.0.1](https://github.com/AraneaDev/theseus/compare/v2.0.0...v2.0.1) (2026-12-13)

### Bug Fixes

* Wait for the version on main to be published before preparing another release PR. This prevents duplicate changelog entries and unintended version bumps during acceptance.

## [2.0.0](https://github.com/AraneaDev/theseus/compare/v1.0.1...v2.0.0) (2026-12-13)


### ⚠ BREAKING CHANGES

* Docker shares must stay under /home/theseus or /workspace, and private recipes cannot override the selected daemon. Headless check labels and MCP recipe overviews have changed. Starter recipes use dedicated input directories.

### Features

* isolate Docker comparisons and gate releases on full acceptance ([#41](https://github.com/AraneaDev/theseus/issues/41)) ([0a2a7d8](https://github.com/AraneaDev/theseus/commit/0a2a7d8645cefc9f308db2b54500288bbb97a005))

## [1.0.1](https://github.com/AraneaDev/theseus/compare/v1.0.0...v1.0.1) (2026-11-17)


### Bug Fixes

* **host:** sample terminal modes after taking a poll's output ([#36](https://github.com/AraneaDev/theseus/issues/36)) ([23e3a91](https://github.com/AraneaDev/theseus/commit/23e3a91804e7c62f070b4f7ec5d69a49b419d374))

## [1.0.0](https://github.com/AraneaDev/theseus/compare/v0.1.0...v1.0.0) (2026-11-17)


### ⚠ BREAKING CHANGES

* schema 10 recipes with [docker] need --allow-privileged-daemon.

### Features

* require --allow-privileged-daemon for a recipe with a docker block ([#33](https://github.com/AraneaDev/theseus/issues/33)) ([19eba8b](https://github.com/AraneaDev/theseus/commit/19eba8ba9b668d3c5da94f5b64289b2c250a72a1))

## [0.1.0](https://github.com/AraneaDev/theseus/compare/v0.0.1...v0.1.0) (2026-11-16)


### Features

* **recipe:** declare guest prerequisites with a schema 9 requires block ([#29](https://github.com/AraneaDev/theseus/issues/29)) ([4a08e71](https://github.com/AraneaDev/theseus/commit/4a08e7166be21f81072cae62da7873eab23bf2ba))
* **recipe:** give the guest a private Docker daemon with a schema 10 docker block ([#31](https://github.com/AraneaDev/theseus/issues/31)) ([899f6aa](https://github.com/AraneaDev/theseus/commit/899f6aa54c995679ac585e972da186830b410a83))


### Bug Fixes

* **serve:** accept an inherited local stream socket as stdio ([#28](https://github.com/AraneaDev/theseus/issues/28)) ([282ce42](https://github.com/AraneaDev/theseus/commit/282ce42cc9e4dc53f65e0bd9804b999ad3fdc458))

## 0.0.1 (2026-11-15)


### Features

* add bounded JSON command evidence ([c19df0a](https://github.com/AraneaDev/theseus/commit/c19df0a6e83faf09771b6206c07fdc3b50474590))
* add bounded MCP protocol observations ([e9542ed](https://github.com/AraneaDev/theseus/commit/e9542edff96fd9c48e5f24526253530d588bbf78))
* add independent native host package and fixture ([405b382](https://github.com/AraneaDev/theseus/commit/405b38264bba0cee47ccd422aecab27c56cbdbfa))
* add pure downgrade contracts and refusal assessment ([c465178](https://github.com/AraneaDev/theseus/commit/c46517833b05cf6e01b097acc892748972032dee))
* add reproducible local plugin fixtures ([755bc48](https://github.com/AraneaDev/theseus/commit/755bc48afaf24ab6efd0a962bc34e17ea6a3857a))
* add rollback policy and report proof foundation ([9f80083](https://github.com/AraneaDev/theseus/commit/9f80083c001696be8005ff88205a1db09c0ffa2e))
* add safe changed and mapped backup comparisons ([cc73237](https://github.com/AraneaDev/theseus/commit/cc732375d72a1f89bef49091a66f016f98e7e3b8))
* add validated recipes and lifecycle evidence foundation ([fb87a53](https://github.com/AraneaDev/theseus/commit/fb87a536a65804f3114ba7558a61d7b34bb57798))
* animate Theseus entering and leaving the labyrinth ([a217169](https://github.com/AraneaDev/theseus/commit/a217169391917bb35db602b26e5bb58ea76dfbb8))
* bind MCP lifecycle registration and preservation evidence ([cd50604](https://github.com/AraneaDev/theseus/commit/cd506042851450a30b3c437def10bd3430b84d48))
* **cli:** expose the owned stdio MCP server ([1ca0bdb](https://github.com/AraneaDev/theseus/commit/1ca0bdb32baed4aad12c692859d87391bc804887))
* **comparison:** add CLI and shared TUI workbench ([8b574e8](https://github.com/AraneaDev/theseus/commit/8b574e8d70de9b9061aaafdc153c83adcf95816e))
* **comparison:** add real acceptance and 0.7 release examples ([0aafed8](https://github.com/AraneaDev/theseus/commit/0aafed896bfed7512076fbeda752f17a41a41449))
* **comparison:** add validated suites and pure evidence comparison ([85b0072](https://github.com/AraneaDev/theseus/commit/85b007266cf41ebe0c795ab770af9fd6a402d6d3))
* **comparison:** persist and run suites through shared engine ([d46d1b8](https://github.com/AraneaDev/theseus/commit/d46d1b8907f03042775071792e4a89155b6fe332))
* declare recipe scenarios and separate evidence schemas ([1d73bdb](https://github.com/AraneaDev/theseus/commit/1d73bdbc7e8458a95a66e7f80acf025e8793e93b))
* deliver interactive lifecycle evidence workbench ([98dd698](https://github.com/AraneaDev/theseus/commit/98dd6989176eceacd1fc35a7752e701090728171))
* execute Docker lifecycle scenarios with headless reports ([745b51d](https://github.com/AraneaDev/theseus/commit/745b51d106d813c80c9ed5cffa043b777dca275f))
* execute explicit rollback with verified failure and restoration ([3073ea7](https://github.com/AraneaDev/theseus/commit/3073ea7e7f6316c0598b72411df3aad0231cc362))
* **host:** add locked ledgers and effective principal facts ([52091da](https://github.com/AraneaDev/theseus/commit/52091da69fd3f2c3c88dc9b9dc3c35a78e82b4ec))
* **host:** add native command and owned suspended launch ([4cd8764](https://github.com/AraneaDev/theseus/commit/4cd8764e9f8cff4276db8be4cf8c8b3c7163402c))
* **host:** add owned interruptible child pipe endpoints ([8be36b0](https://github.com/AraneaDev/theseus/commit/8be36b03bb8cce59eea61a351304297d3be97ff9))
* **host:** add pinned filesystem capabilities and native identity ([acdfe7b](https://github.com/AraneaDev/theseus/commit/acdfe7b2cc82bcf28ce82ab1505b86f1e9c2c6d0))
* **host:** add staged atomic publication with native durability scopes ([620c15c](https://github.com/AraneaDev/theseus/commit/620c15c15df4bb26a455ad551b38f13c785e9413))
* **host:** own bounded inherited stdio transport ([7acffa2](https://github.com/AraneaDev/theseus/commit/7acffa233bc0eca14bba83e15941bffe99834b17))
* integrate explicit downgrade policies and proof ([f7c28e0](https://github.com/AraneaDev/theseus/commit/f7c28e08f9dbf4607647b72ba4a62bdea4eaa5bd))
* integrate MCP checks with shared Docker outcomes ([4cbfb7a](https://github.com/AraneaDev/theseus/commit/4cbfb7a62a43750fdb8e648d2fd26d80a1a55c2d))
* **mcp:** coordinate fair requests and owned bounded shutdown ([53ea51f](https://github.com/AraneaDev/theseus/commit/53ea51f68884292b1bd51cc94c86ca18ad86b728))
* **mcp:** retain query ownership across cancellation and deadlines ([94add75](https://github.com/AraneaDev/theseus/commit/94add75c1e268bd51f883addc32c58242c5f18b3))
* **mcp:** run admitted recipes through the shared engine ([5754512](https://github.com/AraneaDev/theseus/commit/57545123bfea1a108ffb19f6767b0e2fcd17a47a))
* **native:** add bounded fixture helper and native qualification ([c6c1bd7](https://github.com/AraneaDev/theseus/commit/c6c1bd77d7c9ae4d70e3a14b5277dec3cb34d22e))
* **native:** add bounded helper file operations and client actions ([8dd1986](https://github.com/AraneaDev/theseus/commit/8dd198665141a1467a2957acf48480442e3a4126))
* **native:** add installer-managed service checks and platform ports [skip ci] ([2fb9c73](https://github.com/AraneaDev/theseus/commit/2fb9c7375499446ac6e63a376e1c08c931c7e6d3))
* **native:** add owned typed fixture client and recovery checks ([1404599](https://github.com/AraneaDev/theseus/commit/1404599b7188a86f6e9ddbf2aa9c86edf81b80d2))
* **native:** bound helper frames and incremental decoding ([43f5928](https://github.com/AraneaDev/theseus/commit/43f592854ee2418d3ea2912a44e831148a9b3568))
* **native:** classify refused service inspections without native text ([ecbab9e](https://github.com/AraneaDev/theseus/commit/ecbab9eef0a26b42d827471f7ffe88246aba25e5))
* **native:** define bounded v2 protocol and shared framing ([f789f5d](https://github.com/AraneaDev/theseus/commit/f789f5dff4e47f9d0fb4110bf0191cca1579c7b9))
* **native:** define helper handshake domain ([0a6ff62](https://github.com/AraneaDev/theseus/commit/0a6ff623c598c4739bdfdecd9168fdb91350c7be))
* **native:** implement v2 codecs session guard and ledger replay ([b883dcb](https://github.com/AraneaDev/theseus/commit/b883dcbd57960a3696e5d2e38279eafb69874b03))
* **native:** integrate desktop lifecycles and qualified launchers [skip ci] ([7e5b2bd](https://github.com/AraneaDev/theseus/commit/7e5b2bd581cb015fa576160d6dc54262fc3612e1))
* **native:** integrate lifecycle adapters and original-identity recovery [skip ci] ([fdab2a8](https://github.com/AraneaDev/theseus/commit/fdab2a89fb3774ba4f688d5c8ecc8f97f3ac4cc3))
* **native:** persist helper ledger and acquisition intents ([c8723ef](https://github.com/AraneaDev/theseus/commit/c8723efb654507bf1f8ef37f316ef56b3aae5042))
* **native:** settle owned lifetimes and installed entry proofs ([1f812a0](https://github.com/AraneaDev/theseus/commit/1f812a0b3a09c36592e6bd198746ee09d7d87081))
* **native:** validate terminal helper handshakes ([dddc3f2](https://github.com/AraneaDev/theseus/commit/dddc3f271bff7aae9f0c38d8d5310a26174618bb))
* rehearse plugin lifecycle with scoped proof ([321b671](https://github.com/AraneaDev/theseus/commit/321b67147dedf68098593b62a1e9c38eb7f4241d))
* supervise bounded duplex child streams ([96ad32e](https://github.com/AraneaDev/theseus/commit/96ad32e4986b5574447ca02a9c904c5d25b60752))
* **tui:** add bounded typed evidence and safe log pages ([6e57b49](https://github.com/AraneaDev/theseus/commit/6e57b4924367a19e1cb241563c8a695f76e42482))
* **tui:** click native evidence selector tabs with --mouse ([6e2b72b](https://github.com/AraneaDev/theseus/commit/6e2b72bf1926a56d1c65d6a5b1fa3c182a2136bb))
* **tui:** coalesce asynchronous live evidence refresh ([db67d94](https://github.com/AraneaDev/theseus/commit/db67d94c4d576ac39e52889def50ced06302fd62))
* **tui:** editor gutter, live progress, help overlay, NO_COLOR, first-failure focus and filter highlights ([3da09f6](https://github.com/AraneaDev/theseus/commit/3da09f6baa4714c0de7c90fb6c57988398d1953c))
* **tui:** editor opens at the top with a line gutter and light TOML colours ([120e0dd](https://github.com/AraneaDev/theseus/commit/120e0dd94977b4d34ca8c7c003b4892c9f38972a))
* **tui:** group the preview environment and label the plugin contract ([e44d29b](https://github.com/AraneaDev/theseus/commit/e44d29b2d93e3e11505d3021bce98cc708029cbc))
* **tui:** help overlay, NO_COLOR, open on first failure, filter highlighting ([14885ad](https://github.com/AraneaDev/theseus/commit/14885ade4034bf7f08119bfb2ebc59c4b1144730))
* **tui:** integrate cached evidence windows and log navigation ([7e2fad9](https://github.com/AraneaDev/theseus/commit/7e2fad9804676dbdf35da25628536af78bd00b34))
* **tui:** native evidence views share the workbench header, tabs and footer ([da4685c](https://github.com/AraneaDev/theseus/commit/da4685c7a758eeaa2efac6b0142c85cb3ccedc24))
* **tui:** readable preview, status glyphs, context-aware footer and evidence counts ([b76093b](https://github.com/AraneaDev/theseus/commit/b76093bebf763fc4ae108b6b7ce61549b756da27))
* **tui:** readable preview, status glyphs, mode-aware footer and evidence counts ([7fcbea9](https://github.com/AraneaDev/theseus/commit/7fcbea909b8215295da90130fc55888bee4b48f3))
* **tui:** running rows, opt-in --mouse, y copy via OSC 52, f/F problem jumps ([09be462](https://github.com/AraneaDev/theseus/commit/09be462f22cbcb3f6835cf34d38d7434b7035bfd))
* **tui:** running rows, opt-in --mouse, y to copy via OSC 52, f/F problem jumps ([2477340](https://github.com/AraneaDev/theseus/commit/24773403d09e5a446655f10b7f8ce0e6dc0b7a1c))
* **tui:** sectioned suite preview, adaptive selectors and live run activity ([98527fe](https://github.com/AraneaDev/theseus/commit/98527fe2c3e56b25655a59966bda53a691b5e707))
* **tui:** show 'running' in the header while a run is active ([21ae8a8](https://github.com/AraneaDev/theseus/commit/21ae8a8b75fa1534b08fe205423862907c333ec5))
* **tui:** show 'running' in the header while a run is active ([43a2874](https://github.com/AraneaDev/theseus/commit/43a287422faabf79785589493abc21f74245e0dc))
* verify MCP lifecycle with supplied native clients ([04cc87d](https://github.com/AraneaDev/theseus/commit/04cc87db9111c50d3f3c72826542e67a94b1dc2b))
* verify rollback after interrupted upgrades ([0fe1bee](https://github.com/AraneaDev/theseus/commit/0fe1bee8f5da8fda591a6d076e583959bdddf6a9))


### Bug Fixes

* abort duplex on late worker completion failures ([60434fc](https://github.com/AraneaDev/theseus/commit/60434fc0b50ee523ef0a0b006a45f780f85a6e4e))
* bind MCP plugin launches to exact source identity ([f1977c7](https://github.com/AraneaDev/theseus/commit/f1977c755113fff1788882c766b471877a4466f0))
* bound subprocess streams after direct child exit ([f37988a](https://github.com/AraneaDev/theseus/commit/f37988add630fbe03dc5ab3b0dd0d5f066573624))
* **ci:** bootstrap real systemd user manager on its own managed bus ([566194f](https://github.com/AraneaDev/theseus/commit/566194fddc71177e18377e6c512a7fe31997a8ce))
* **ci:** correct Windows validation and share lifecycle fixtures [skip ci] ([ad4d344](https://github.com/AraneaDev/theseus/commit/ad4d3447952525c66d186872bc8ab539bb3944c1))
* **ci:** retain config errors and keep manager planning portable ([ed50348](https://github.com/AraneaDev/theseus/commit/ed50348a8cb6f498cb1c39dc96fbacb1106c5e4b))
* **comparison:** bound derived evidence and JSON serialization ([8b0f8b3](https://github.com/AraneaDev/theseus/commit/8b0f8b3bd368f9d3ebbe9de7951ab1016f716afb))
* **comparison:** durably create evidence and retain transport errors ([ac5c78a](https://github.com/AraneaDev/theseus/commit/ac5c78a458697c72b9bef4820b8d6c373b6c6732))
* **desktop:** satisfy clippy 1.100 needless_bool in is_source_owned_headless ([47f89f3](https://github.com/AraneaDev/theseus/commit/47f89f3a88522ce38bd24270ae2b19c3bd1238a6))
* duplex heartbeat deadline flake; mouse clicks on native selector tabs ([14243f3](https://github.com/AraneaDev/theseus/commit/14243f3ffbbee948d65e7e026b25cfc76982968f))
* gate all required captures and reject empty fault selections ([ce29e0a](https://github.com/AraneaDev/theseus/commit/ce29e0adfe5283a13bf331013b915e8550b908cc))
* **host:** adopt native retained-root replacement with explicit unknown state ([cc6303b](https://github.com/AraneaDev/theseus/commit/cc6303b495ffb9328e2265f3b4be65dc9248d4bc))
* **host:** close cleanup race and probe Windows pipe identity ([6aec15f](https://github.com/AraneaDev/theseus/commit/6aec15f99d74b2a7c6c137ec5e9aea3026286b53))
* **host:** correct native exports and strengthen filesystem proofs ([308cbc2](https://github.com/AraneaDev/theseus/commit/308cbc2cca2396050de7d225b4d7a4e3c255b2db))
* **host:** enumerate pinned Windows directories with a guarded cursor ([eacd383](https://github.com/AraneaDev/theseus/commit/eacd383843957ba60b5f046829fc6af37bb8c20d))
* **host:** keep publication temporaries distinct from native destinations ([854b7df](https://github.com/AraneaDev/theseus/commit/854b7df534e10448dce3e83910cecbe044687835))
* **host:** preserve native Windows directory name code units ([3f574b2](https://github.com/AraneaDev/theseus/commit/3f574b26e8c6b3aa12a5791745f7682de6d10f1f))
* **host:** preserve pending pipe ownership and Darwin compatibility ([88a466b](https://github.com/AraneaDev/theseus/commit/88a466b27061f37a3c44ec84d639316e6c5c30b3))
* **host:** prove native pipe identities before transport admission ([f7954cc](https://github.com/AraneaDev/theseus/commit/f7954cc58dce495c5d0fbbc7a84554ed45fc89b5))
* **host:** qualify native macOS and Windows stdio accurately ([b1e3444](https://github.com/AraneaDev/theseus/commit/b1e34440e2da0cfba3a0675e0de2905992507c57))
* **host:** qualify Python pipes through checked local NPFS identities ([40e0574](https://github.com/AraneaDev/theseus/commit/40e0574928de3b3fc61b8bd6513d8a5a12a78083))
* **host:** retain truthful launch history and cleanup requests ([4e7065d](https://github.com/AraneaDev/theseus/commit/4e7065d7f16cabba19a4aa687fa18fecebb9b234))
* **host:** retain typed fixture spawn failures through cleanup ([6c8ac38](https://github.com/AraneaDev/theseus/commit/6c8ac38f914176d4057c1a68fd50d5240df1550c))
* **host:** satisfy native Windows directory-length lint ([19c0122](https://github.com/AraneaDev/theseus/commit/19c0122ba9db871b3d740e5c22642c5cfa16f8c8))
* **host:** satisfy Windows pipe strict clippy checks ([fb49dd4](https://github.com/AraneaDev/theseus/commit/fb49dd48e412f53995086e0c726abf9816a73b98))
* **launchd:** name the unrecognised runtime state token in parse errors ([7b6e666](https://github.com/AraneaDev/theseus/commit/7b6e6664c62d34332d6771e1e001afed65a8b382))
* **mcp:** keep recipe source details out of public diagnostics ([1fe3fce](https://github.com/AraneaDev/theseus/commit/1fe3fce4a2c0e5da8b3e56ba43b2cc78eada9cf6))
* **mcp:** retain native and panic owners through diagnostic unwinding ([e974c8c](https://github.com/AraneaDev/theseus/commit/e974c8c8b19103afd31f1771124328bbd0f09da2))
* **native:** address eighth combined CI run failures ([d93ca45](https://github.com/AraneaDev/theseus/commit/d93ca45f5151a6a10943f42cbe7d4520ee3642f2))
* **native:** address eleventh combined CI run failures ([3fe1cc5](https://github.com/AraneaDev/theseus/commit/3fe1cc5dcf0aebdeb642cd9387c4aa5063b7f6f9))
* **native:** address fifth combined CI run failures ([1f47516](https://github.com/AraneaDev/theseus/commit/1f47516d583df37fe4ae202041fc91c0e6ca6947))
* **native:** address fourteenth combined CI run failures ([86e8f5b](https://github.com/AraneaDev/theseus/commit/86e8f5bd090c2dcd106ba8871e03eb04c8d6b3a0))
* **native:** address fourth combined CI run failures ([10ece71](https://github.com/AraneaDev/theseus/commit/10ece719c94018a9205dbd5f94193fb46f055595))
* **native:** address ninth combined CI run failures ([7f1fa00](https://github.com/AraneaDev/theseus/commit/7f1fa00902554207960f6020a54e535c47d962e4))
* **native:** address sixth combined CI run failures ([95586ff](https://github.com/AraneaDev/theseus/commit/95586ffe0c2571618e84e4110d644cfdd5efe1ad))
* **native:** address tenth combined CI run failures ([7f703ea](https://github.com/AraneaDev/theseus/commit/7f703ea6bdf609e447626047dfbf5470387a2246))
* **native:** address third combined CI run failures ([f9f67b8](https://github.com/AraneaDev/theseus/commit/f9f67b87617283feaa951b82782c1994424c3293))
* **native:** address thirteenth combined CI run failures ([5273464](https://github.com/AraneaDev/theseus/commit/5273464cd5eeb624218794555624564ef2beef57))
* **native:** address twelfth combined CI run failures ([118e434](https://github.com/AraneaDev/theseus/commit/118e4343d5cdeb8fa68eff9503588e2d36eab3b6))
* **native:** admitted SCM transitions open a fresh runtime interval ([1ff9932](https://github.com/AraneaDev/theseus/commit/1ff99323df8077977a20023e912a137de8da627f))
* **native:** close stopped SCM runtime intervals and classify launchd inspection ([daf9b66](https://github.com/AraneaDev/theseus/commit/daf9b66086f31578ec4c41d148660c0157e6b711))
* **native:** close stopped SCM runtime intervals, classify launchd inspection, remove dead code ([4feef00](https://github.com/AraneaDev/theseus/commit/4feef00df93fee6c1cc67ec36e20a91299c3bc90))
* **native:** identify delete-pending SCM records by their DeleteFlag ([e181209](https://github.com/AraneaDev/theseus/commit/e181209281945f76726e571faf230a3f107c5f46))
* **native:** recognise delete-pending SCM records while polling deletion ([0df8659](https://github.com/AraneaDev/theseus/commit/0df865976ded7e9c93090a4f4dfe4188d5cf05ef))
* **native:** satisfy full cross-platform workspace lint ([731838a](https://github.com/AraneaDev/theseus/commit/731838ac8fc2d41fa4129bb0135cd442848be06e))
* **plugin:** bind semantic scalars and bound harness inspections ([4e33c71](https://github.com/AraneaDev/theseus/commit/4e33c71e5ef80dfb97fbbd8845798af78e53d130))
* preserve interactive quit error and cancellation boundaries ([49b2c9e](https://github.com/AraneaDev/theseus/commit/49b2c9eaa125fc1c8e40d3bcd931b8584cfe0213))
* preserve MCP acquisition evidence and disposition ([5f9749e](https://github.com/AraneaDev/theseus/commit/5f9749ee9d9ddfa2df6598b3ae39e7f8fc706dec))
* preserve native terminal modes and queued input ([b84bf70](https://github.com/AraneaDev/theseus/commit/b84bf701e6fede26692c91c3b25b5b28ed6919c7))
* preserve opaque MCP pagination cursors ([7b5f146](https://github.com/AraneaDev/theseus/commit/7b5f14679bd6bf785296b2c7b97267df6b4fb2f2))
* preserve ordinary legacy rollback-prefixed check IDs ([ea1309b](https://github.com/AraneaDev/theseus/commit/ea1309bfa835e34c5204df3f0197526b75c48eab))
* preserve TUI failures and measure evidence scrolling ([6b91179](https://github.com/AraneaDev/theseus/commit/6b91179748b72c9dd26301bc7f7a7aa9a7117565))
* reject unobserved descendants in filesystem checks ([9cfa9f7](https://github.com/AraneaDev/theseus/commit/9cfa9f7be1df679995935d5730768f37d9d0df3d))
* render MCP identity from the selected protocol era ([79d1cec](https://github.com/AraneaDev/theseus/commit/79d1cecd0179cd894d7435be69af4c54c8ba136c))
* retain host group leader identity through cleanup ([8ace65b](https://github.com/AraneaDev/theseus/commit/8ace65bc213da6a80195e4d9ea2bab8c6b671eda))
* retry terminal cleanup and complete native controls ([232ed13](https://github.com/AraneaDev/theseus/commit/232ed13e267878f4724887f659db90bd48ceb715))
* revoke forward authorization on incomplete checkpoint captures ([57e9791](https://github.com/AraneaDev/theseus/commit/57e9791a82a4776b11965f7238f4ed6ae637277c))
* stop duplex workers before setup abort can unwind ([48ffe84](https://github.com/AraneaDev/theseus/commit/48ffe84f5eb5689c30fdbed7512061d58d571cda))
* **tui:** build the native outcome glyph from the theme so NO_COLOR applies ([a78746f](https://github.com/AraneaDev/theseus/commit/a78746f39694f57a2c81b19664c0debda2352414))
* **tui:** de-duplicate the header outcome and hide it in comparison previews ([ffc505a](https://github.com/AraneaDev/theseus/commit/ffc505ada50aef171881a9677ad7ccb77ff21d99))
* **tui:** keep live activity whole on narrow headers and name scenarios consistently ([c0b1ed9](https://github.com/AraneaDev/theseus/commit/c0b1ed9672a290fbefeb88b6ae0da9e50eb01a87))
* **tui:** keep the exact 'Outcome: &lt;word&gt;' text in native views ([81cc7e6](https://github.com/AraneaDev/theseus/commit/81cc7e6cbac49d988cff96e05fb21de16f4db884))
* **tui:** only count browsing a report as navigation for first-failure selection ([73fb4fc](https://github.com/AraneaDev/theseus/commit/73fb4fc590a9dd831d16685973017bd47c8371ec))
* **tui:** preserve selected comparison context on narrow screens ([969b209](https://github.com/AraneaDev/theseus/commit/969b209415e8ff9e454b22ae57f59a872dca25c5))
* **tui:** project preview editor by complete grapheme cells ([86c54d8](https://github.com/AraneaDev/theseus/commit/86c54d83fdaf1ca63256b782d5ef8b5d5b41cc77))
* **tui:** reject stale and short log navigation pages ([3c539d5](https://github.com/AraneaDev/theseus/commit/3c539d58b41492a5ca06f33b31b186ea67520def))
* validate required rollback command invocation shapes ([81d33bf](https://github.com/AraneaDev/theseus/commit/81d33bf527ba29d7dab0fa2305a482ce42966874))
* **validation:** scope early terminal tracing to its stage ([7a1814f](https://github.com/AraneaDev/theseus/commit/7a1814fdbe247dfaa40b53f2a765b24c011a6f57))
* **validation:** stop Docker transition flake and /tmp leaks ([a9f079a](https://github.com/AraneaDev/theseus/commit/a9f079ac99dc3240ab61069fccbddd8c20fd82ec))
* **validation:** stop Docker transition flake and /tmp leaks ([6d6cea9](https://github.com/AraneaDev/theseus/commit/6d6cea9ca8363b10c5ba4c732050bd90efa67dbb))
* verify container completion and restore signal exits ([7fa71e7](https://github.com/AraneaDev/theseus/commit/7fa71e7a354815ae618eb5f1fde57851b1d1ec5a))


### Refactoring

* break up god functions into orchestrators and helpers ([b4dffac](https://github.com/AraneaDev/theseus/commit/b4dffac3d4b903ec64b55248879d76417e6ec02c))
* decompose large files (quick wins, no logic changes) ([9172599](https://github.com/AraneaDev/theseus/commit/9172599a2925448e1b3528336d6dce6bb4997630))
* **engine:** split native owners and recovery outcome aggregation into child modules ([1adc01f](https://github.com/AraneaDev/theseus/commit/1adc01f3fc3bf20a1008de2386a4435889d05bad))
* extract large broker-event arms and ledger replay sections ([4e90603](https://github.com/AraneaDev/theseus/commit/4e90603edc3c6e7e2c5b21ba1cefeb2818f3b2a9))
* extract shared rollback recovery contracts ([96b8143](https://github.com/AraneaDev/theseus/commit/96b81433b8be00c5921f974dd7dab9b5feb2401b))
* **helper:** split BrokerServer::start_inner into start steps ([237688f](https://github.com/AraneaDev/theseus/commit/237688fc5ace21a71bf61c5bb2ee9a27ec338408))
* **helper:** split Worker::advance_at into per-phase steps ([f5f1fbe](https://github.com/AraneaDev/theseus/commit/f5f1fbedbd395d0937177ad0808692ff36af6377))
* **helper:** split Worker::begin into admission, catalog and commit steps ([79f6bee](https://github.com/AraneaDev/theseus/commit/79f6beea5888682d2d9449771dddc644b8794206))
* move inline test modules into child files ([f654bbf](https://github.com/AraneaDev/theseus/commit/f654bbf66e2000865600cac6871af858a12dba1b))
* **native-helper:** split broker_transport server into submodules ([9363ce2](https://github.com/AraneaDev/theseus/commit/9363ce243c057e72f3532846cf6c0b4d5b2c8f1e))
* **native-helper:** split start_inner, Worker::begin and advance_at into steps ([b8ab7b9](https://github.com/AraneaDev/theseus/commit/b8ab7b99b42d966c4a23af9f200c07a725c54d61))
* **native-helper:** split worker.rs into submodules ([9805a3e](https://github.com/AraneaDev/theseus/commit/9805a3e131d27f3ce6cf59bc71adf888d8015396))
* **native-protocol:** split v2/broker.rs into header, desktop, bind, state and ledger_view modules ([0c2e068](https://github.com/AraneaDev/theseus/commit/0c2e0680ba7b1be6d689f3b01b64eada2d358b65))
* **native:** split integration model into a directory module ([ca1a7b1](https://github.com/AraneaDev/theseus/commit/ca1a7b1c269e0aedc4d14c801229097901046a74))
* remove Knossos-confirmed dead code and break the engine module cycle ([5402e00](https://github.com/AraneaDev/theseus/commit/5402e0046001af4c1a55aaf7289c0ca5876c09c9))
* remove Knossos-confirmed dead code and break the engine module cycle ([cabd1ac](https://github.com/AraneaDev/theseus/commit/cabd1ac1f1f8cb0d08c1e7c024653fe402a633ab))
* **scm:** split Windows native boundary into child modules ([a1bb1ad](https://github.com/AraneaDev/theseus/commit/a1bb1ad50efe46b42dbfe41301499c1d1fe100cd))
* split desktop driver and mcp_server types into child modules ([b03060e](https://github.com/AraneaDev/theseus/commit/b03060ebb15c9bd6af0a504ab300184ffceb5bba))
* split desktop/linux.rs and integration/service.rs into child modules ([9a618e3](https://github.com/AraneaDev/theseus/commit/9a618e35ca6d049bdcfdd1504ca1f531c6d80f86))
* split driver hook composition and broker bind/session helpers ([aa3cd30](https://github.com/AraneaDev/theseus/commit/aa3cd30555c899f651a78768d7ec6683945d8854))
* split integration driver and MCP coordinator into child modules ([e07aff9](https://github.com/AraneaDev/theseus/commit/e07aff9e7d3903eca145e3a969ff5620a95e814f))
* split launch, systemd, ledger replay arms and Windows SCM (no logic changes) ([8d3b169](https://github.com/AraneaDev/theseus/commit/8d3b169324eae1b7b0669387152ebbe61793391d))
* split long rollback, recipe, CLI and check functions into helpers ([8057b66](https://github.com/AraneaDev/theseus/commit/8057b66ff9fc32bd0741a24e9db75267282ec29d))
* split native integration journal/report/pair validators into section helpers ([d85b834](https://github.com/AraneaDev/theseus/commit/d85b83441d3812e27f6da5a55b84ee7fae8d8e23))
* split native launch, systemd manager and ledger replay arms into child modules ([bbdf3bc](https://github.com/AraneaDev/theseus/commit/bbdf3bc74f078b3c750580d7b38645aec75b4bef))
* split native recovery admission, attempt steps and completion classification ([caff0c7](https://github.com/AraneaDev/theseus/commit/caff0c72bb97094ff7020f1122cfea7d031b6129))
* split run_native phases into selected/native_run helpers ([a5a6a5e](https://github.com/AraneaDev/theseus/commit/a5a6a5ed38f3acba3af8a02e807404b51381196e))
* split RunProjector and v2 protocol types into child modules ([ff2c02b](https://github.com/AraneaDev/theseus/commit/ff2c02b7e992446cc390b94d71bec0912c6a0916))
* split the remaining large modules (no logic changes) ([db56de8](https://github.com/AraneaDev/theseus/commit/db56de8bc8c50d8a4c7792b7d39cf39a59539f40))
