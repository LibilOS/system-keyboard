# Teclado de LibilOS (`libilos-keyboard`)

Teclado virtual independiente para aplicaciones Wayland y Android en LibilOS.

- Se conecta al compositor mediante `zwp_input_method_v2`, `zwp_virtual_keyboard_v1` y `wlr-layer-shell` (scope `libilos-teclado`).
- Se coordina con `libilos-shell` a través del servicio D-Bus de sesión `org.libilos.Teclado` en `/org/libilos/Teclado`.
- Gestiona localmente sugerencias en español (`/usr/share/dict/spanish`), aprendizaje local (`palabras.json`), historial temporal de portapapeles (`wl-paste`) y respuesta háptica (`libilos_kit::vibra`).
