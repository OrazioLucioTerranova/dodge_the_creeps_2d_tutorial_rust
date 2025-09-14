# Dodge the Creeps (Rust Implementation)

This repository contains my personal Rust implementation of the [**Dodge the Creeps**](https://docs.godotengine.org/en/stable/getting_started/first_2d_game/index.html) tutorial from the [official Godot documentation](https://docs.godotengine.org/).  

The original tutorial is written in **GDScript**, but here I’ve re-implemented all gameplay logic in **Rust**, using [godot-rust](https://github.com/godot-rust/gdext).  

## 🎮 About the Game

In **Dodge the Creeps**, you control a character who must survive as long as possible while avoiding incoming enemies (“creeps”) that spawn randomly. Your score increases the longer you last.  

I built this project mainly to get **hands-on practice with godot-rust** and to explore how concepts from the official tutorial translate from GDScript into Rust.  

## 🔑 Notable Differences from the GDScript Tutorial

Although this project is almost a **1:1 conversion from GDScript**, I made a few adjustments for clarity and practicality in Rust:  

- **Node lookups**: Instead of calling `get_node()` whenever a node was needed, I used the **`OnReady` functionality** to find nodes at startup and store them for future calls.  
- **Signals**: Instead of connecting signals in the Godot editor, I connected them directly in **Rust code** for better visibility and maintainability in a code-only workflow.  

## 📜 License

- The Rust code in this repository is licensed under the **Apache License 2.0**.
- Tutorial concept and assets come from the [Godot documentation](https://docs.godotengine.org/en/stable/getting_started/first_2d_game/index.html) and are subject to their license and attribution guidelines.
