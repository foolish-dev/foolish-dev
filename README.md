[![foolish-dev: agents, models, dotfiles, offensive security](assets/banner-light.svg)](https://github.com/foolish-dev)

<a href="https://buymeacoffee.com/cardoffoolm"><img src="assets/coffee.svg" width="160" alt="buy me a coffee — support foolish-dev"></a>

![arch](https://img.shields.io/badge/arch-1a1b26?style=flat-square&logo=archlinux&logoColor=7dcfff)
![niri](https://img.shields.io/badge/niri-1a1b26?style=flat-square&logo=wayland&logoColor=7aa2f7)
![zsh](https://img.shields.io/badge/zsh-1a1b26?style=flat-square&logo=zsh&logoColor=9ece6a)
![nvim](https://img.shields.io/badge/nvim-1a1b26?style=flat-square&logo=neovim&logoColor=9ece6a)
![tmux](https://img.shields.io/badge/tmux-1a1b26?style=flat-square&logo=tmux&logoColor=73daca)
![rust](https://img.shields.io/badge/rust-1a1b26?style=flat-square&logo=rust&logoColor=e0af68)
![ollama](https://img.shields.io/badge/ollama-1a1b26?style=flat-square&logo=ollama&logoColor=c0caf5)
![hugging face](https://img.shields.io/badge/hugging%20face-1a1b26?style=flat-square&logo=huggingface&logoColor=e0af68)

Rust tools, local LLMs and an Arch desktop that rebuilds from bare metal. Most of it runs on an ASUS ROG Flow Z13.

## Projects

| Repo | What it is |
| --- | --- |
| [teleia](https://github.com/foolish-dev/teleia) | Minimal terminal coding agent in Rust. Chats over Ollama or cloud endpoints, runs built-in and MCP tools, keeps sessions in SQLite. |
| [thanatos-linux](https://github.com/foolish-dev/thanatos-linux) | Niri + Noctalia dotfiles for Arch and CachyOS, installed and deployed by `dotctl` (Rust). |
| [grogu](https://github.com/foolish-dev/grogu) | Paints one palette, from a theme or the current wallpaper, across the shell, compositor, terminals, editors, login screen and ASUS keyboard. |
| [scythe](https://github.com/foolish-dev/scythe) | Offensive-security automation server and MCP client in Rust; a rewrite of the HexStrike AI core. |
| [ogre](https://github.com/foolish-dev/ogre) | Lean Ollama-compatible local LLM server in Rust that drives llama.cpp's `llama-server`. |
| [armoury-crate-linux](https://github.com/foolish-dev/armoury-crate-linux) | Terminal app for the ROG Flow Z13 on Linux: power profiles, battery limit, fans, lighting and Ollama settings, through `z13ctl`. |

## Models

Uncensored Qwen fine-tunes on Hugging Face, published as Q4_K_M GGUF with a vision projector.

| Model | Base | Q4_K_M |
| --- | --- | --- |
| [Janus-35B-HERETIC](https://huggingface.co/FoolDev/Janus-35B-HERETIC) | Qwen 3.6 35B-A3B (MoE) | 21.2 GB |
| [Thanatos-27B-HERETIC](https://huggingface.co/FoolDev/Thanatos-27B-HERETIC) | Qwen 3.8 27B (dense) | 16.8 GB |

```sh
ollama run hf.co/FoolDev/Janus-35B-HERETIC:Q4_K_M
ollama run hf.co/FoolDev/Thanatos-27B-HERETIC:Q4_K_M
```

## Links

[github.com/foolish-dev](https://github.com/foolish-dev) · [huggingface.co/FoolDev](https://huggingface.co/FoolDev)
