# Crates parcheadas

## gpui-pre-windows 0.3.14

Copia de la crate publicada con dos cambios (buscar «Todo:» y `captura`):

1. `src/direct_write.rs`: el texto en gris se rasteriza con la textura
   ClearType 3×1 de DirectWrite y se promedian los tres subpíxeles, como hace
   Skia en Flutter. La textura en gris de DirectWrite (`ALIASED_1x1`) tiene
   muy pocos niveles y a 100 % de escala deja los bordes de las letras en
   escalera.
2. `src/captura.rs` (nuevo), `window.rs`, `events.rs` y
   `directx_renderer.rs`: captura de una ventana oculta para exportar el
   Wrapped a 1080×1920 sin que aparezca nada en pantalla. Una ventana
   registrada recibe el mensaje `WM_CAPTURA`, se dibuja aunque esté oculta y
   el fotograma se lee de la GPU con `render_to_image` (que la crate solo
   expone en pruebas). Esas ventanas pueden medir hasta 16000 px y aceptan
   ratón y teclas simulados (`captura::raton`, `tecla`…) sin capturar el
   ratón real ni seguir su salida (`events.rs`).

Se enlaza desde `[patch.crates-io]` en `rust/Cargo.toml`. Al subir de versión
gpui, volver a copiar la crate nueva y repetir el cambio.
