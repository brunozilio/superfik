# Changelog

## [0.3.0](https://github.com/brunozilio/superfik/compare/v0.2.0...v0.3.0) (2026-11-10)


### ⚠ BREAKING CHANGES

* Superfik's own plugin format (.superfik-plugin/, ${SUPERFIK_PLUGIN_ROOT}); Claude Code plugins are not read

### Features

* /rewind and /retry in the chat, Session::rewind in the SDK ([76503e6](https://github.com/brunozilio/superfik/commit/76503e6a5e6e42d3896a1e158bc2a2b8f68b1103))
* background commands (Bash run_in_background, BashOutput, KillShell) ([821d786](https://github.com/brunozilio/superfik/commit/821d7860eda754dce47d31cca3ef5721ee3b6411))
* **cli:** /btw asks a side question without interrupting the agent ([3f4085b](https://github.com/brunozilio/superfik/commit/3f4085bb21f411210e25342d873d2f543395b086))
* **cli:** /diffs browses the changes full screen ([18e8ba0](https://github.com/brunozilio/superfik/commit/18e8ba0d6a6eaa09ab8005e4dc0741806c43542d))
* **cli:** `superfik`, the terminal chat over the SDK ([ac11269](https://github.com/brunozilio/superfik/commit/ac11269fb002836cf8850a31d7a2bc4abe714aa3))
* **cli:** diffs, word jumps, prompt history across chats, a calmer look ([c8a9761](https://github.com/brunozilio/superfik/commit/c8a9761e72063823bb096a562bbd19504f2deb92))
* **cli:** show what the agent is doing, Claude Code style ([4e1a648](https://github.com/brunozilio/superfik/commit/4e1a6481bbae187f7d4d73de1e8f540f1b680426))
* **cli:** the chat's side calls: a title, the next prompt, heads-ups, a recap ([767e9b6](https://github.com/brunozilio/superfik/commit/767e9b676580bf38d32f0f175bc891e9e87ba292))
* host extensions for the SDK: local folders, MCP servers, in-process tools ([d0107c2](https://github.com/brunozilio/superfik/commit/d0107c214c844ce84c2f3135569e1be8d6b9186f))
* Kiro and GitHub Copilot subscriptions; project and user MCP servers ([004476b](https://github.com/brunozilio/superfik/commit/004476b42410df1fb99bf2b27006e9bf90ebc36f))
* MCP servers from the project and the user, with the owner's approval ([ff6b938](https://github.com/brunozilio/superfik/commit/ff6b9385b43d5f9a29e94cb531d122d3ebf33ff7))
* **mlx:** superfik pull/rm for local models, like ollama ([ad89a48](https://github.com/brunozilio/superfik/commit/ad89a480417e10ee9f1b2ccb7ad0016a3801c681))
* **native:** checkpoints per prompt, and SessionCommand::Rewind ([2cf8d9e](https://github.com/brunozilio/superfik/commit/2cf8d9e09b9f31e5666646baa7035a3643ea3a78))
* one background daemon per computer for every terminal ([fe2ad1b](https://github.com/brunozilio/superfik/commit/fe2ad1bb20969831cf80127371d787f00ab43889))
* plugins are folders in ~/.superfik/plugins; /reload says what is loaded ([857a15a](https://github.com/brunozilio/superfik/commit/857a15a74f15f83e5128e681adf273cac879680a))
* plugins reach a run whole: hooks and MCP servers too (ADR 0019) ([5e42736](https://github.com/brunozilio/superfik/commit/5e4273671ae176eb2f8c7e4827ef82d764d0f91f))
* **pr:** /pr runs the PR gate and a code review before opening the PR ([16b9b2a](https://github.com/brunozilio/superfik/commit/16b9b2adec70ad0c1e3a3a8a11de29c917284b0d))
* **sdk:** side calls on Session: title, suggest, recap, heads_up ([e3c3554](https://github.com/brunozilio/superfik/commit/e3c3554504023a428fdf339e3e01b04c19fbdda6))
* **sdk:** superfik-sdk: sessions, agents, skills, commands, memory and MCP ([9c0618a](https://github.com/brunozilio/superfik/commit/9c0618af769edd17ec240a7621d2a0cbfbd169de))
* Superfik's own plugin format (.superfik-plugin/, ${SUPERFIK_PLUGIN_ROOT}); Claude Code plugins are not read ([acc1218](https://github.com/brunozilio/superfik/commit/acc1218b90010c9e886c4cda90821d0a7e2c9f1b))


### Bug Fixes

* **cli:** link clang's runtime on macOS; Lite keeps its own data ([5d4c879](https://github.com/brunozilio/superfik/commit/5d4c8798322118e5ac8ba2aac01469497b151b28))
* keep secrets in a sealed file, so the keychain stops asking ([6255713](https://github.com/brunozilio/superfik/commit/62557131fc75c13ad50b0179c8ce9d91104eb945))

## [0.2.0](https://github.com/brunozilio/superfik/compare/v0.1.0...v0.2.0) (2026-11-10)


### Features

* **browser:** pin the Linux x86-64 engine ([#20](https://github.com/brunozilio/superfik/issues/20)) ([f049a9a](https://github.com/brunozilio/superfik/commit/f049a9ac3f9434330953c1af7b6408b061d18936))
* **update:** Windows installs update themselves ([#19](https://github.com/brunozilio/superfik/issues/19)) ([35aa65e](https://github.com/brunozilio/superfik/commit/35aa65eee4169bbab94ea1c49580f822968203c5))

## 0.1.0 (2026-11-09)


### Features

* Superfik ([5883cfc](https://github.com/brunozilio/superfik/commit/5883cfc46c9dd139d087d28db92e725b122198c0))

## Changelog
