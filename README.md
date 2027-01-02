# Teclado de LibilOS (`libilos-keyboard`)

Teclado en pantalla para las aplicaciones Wayland, en Rust sobre `libilos-ui`.

- `src/estado.rs`: qué se escribe y qué se corrige. No depende del sistema y se prueba solo.
- `src/vista.rs`: las teclas, los dedos y el dibujo.
- `src/teclado.rs`: `zwp_input_method_v2` y `zwp_virtual_keyboard_v1`.
- `src/servicio.rs`: servicio D-Bus de sesión `org.libilos.Teclado`, para coordinarse con la Shell.
- `src/palabras.rs`: sugerencias en español (`/usr/share/dict/spanish`), palabras propias y lo copiado.

Nada de lo que se escribe sale del teléfono, y en contraseñas, PIN y números no se sugiere, no se aprende ni se enseña la letra en grande.

Fotos en la Mac: `cargo run --release -- CARPETA oscuro claro_otras pin copiado acostado`
