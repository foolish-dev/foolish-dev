[![foolish-dev: agents, models, dotfiles, offensive security](assets/banner-light.svg)](https://github.com/foolish-dev)

<a href="https://buymeacoffee.com/cardoffoolm"><img src="assets/coffee.svg" width="160" alt="buy me a coffee — support foolish-dev"></a>

![arch](https://img.shields.io/badge/arch-0b0a0c?style=flat-square&logo=archlinux&logoColor=ece6da)
![niri](https://img.shields.io/badge/niri-0b0a0c?style=flat-square&logo=wayland&logoColor=ece6da)
![zsh](https://img.shields.io/badge/zsh-0b0a0c?style=flat-square&logo=zsh&logoColor=d61f35)
![nvim](https://img.shields.io/badge/nvim-0b0a0c?style=flat-square&logo=neovim&logoColor=d61f35)
![tmux](https://img.shields.io/badge/tmux-0b0a0c?style=flat-square&logo=tmux&logoColor=ece6da)
![rust](https://img.shields.io/badge/rust-0b0a0c?style=flat-square&logo=rust&logoColor=d61f35)
![ollama](https://img.shields.io/badge/ollama-0b0a0c?style=flat-square&logo=ollama&logoColor=ece6da)
![hugging face](https://img.shields.io/badge/hugging%20face-0b0a0c?style=flat-square&logo=huggingface&logoColor=d61f35)

Rust tools, local LLMs and an Arch desktop that rebuilds from bare metal. Most of it runs on an ASUS ROG Flow Z13.

## Projects

### Local LLMs & agents

| Repo | What it is |
| --- | --- |
| [teleia](https://github.com/foolish-dev/teleia) | Minimal terminal coding agent in Rust. Chats over ogre or cloud endpoints, runs built-in and MCP tools, keeps sessions in SQLite. |
| [ogre](https://github.com/foolish-dev/ogre) | Lean Ollama-compatible local LLM server in Rust that drives llama.cpp's `llama-server`. |
| [scythe](https://github.com/foolish-dev/scythe) | Offensive-security automation server and MCP client in Rust; a rewrite of the HexStrike AI core. |
| [monk](https://github.com/foolish-dev/monk) | Training-free LLM modification (abliteration) — remove censorship from Qwen3, Llama and (experimental) Qwen4 models. A distilled fork of [p-e-w/heretic](https://github.com/p-e-w/heretic). |

### Desktop & theming

| Repo | What it is |
| --- | --- |
| [thanatos-linux](https://github.com/foolish-dev/thanatos-linux) | Niri + Noctalia dotfiles for Arch and CachyOS, installed and deployed by `dotctl` (Rust). |
| [grogu](https://github.com/foolish-dev/grogu) | Paints one palette, from a theme or the current wallpaper, across the shell, compositor, terminals, editors, login screen and ASUS keyboard. |

### ASUS ROG Flow Z13

| Repo | What it is |
| --- | --- |
| [armoury-crate-linux](https://github.com/foolish-dev/armoury-crate-linux) | Terminal app for the ROG Flow Z13 on Linux: power profiles, battery limit, fans, lighting and Ollama settings, through `z13ctl`. |

## Models

Uncensored Qwen fine-tunes on Hugging Face, published as Q4_K_M GGUF. Janus and Thanatos also ship a vision projector; Legion's GGUF is text-only.

| Model | Base | Q4_K_M |
| --- | --- | --- |
| [Janus-35B-HERETIC](https://huggingface.co/FoolDev/Janus-35B-HERETIC) | Qwen 3.6 35B-A3B (MoE) | 21.2 GB |
| [Thanatos-27B-HERETIC](https://huggingface.co/FoolDev/Thanatos-27B-HERETIC) | Qwen 3.8 27B (dense) | 16.8 GB |
| [Legion-35B-A3B-MONK](https://huggingface.co/FoolDev/Legion-35B-A3B-MONK) | Qwen4 35B-A3B (MoE) | 35.5 GB |

```sh
ollama run hf.co/FoolDev/Janus-35B-HERETIC:Q4_K_M
ollama run hf.co/FoolDev/Thanatos-27B-HERETIC:Q4_K_M
ollama run hf.co/FoolDev/Legion-35B-A3B-MONK:Q4_K_M
```

## Links

[github.com/foolish-dev](https://github.com/foolish-dev) · [huggingface.co/FoolDev](https://huggingface.co/FoolDev)
