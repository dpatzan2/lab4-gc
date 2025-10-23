# Nave (Lab 4)

Renderizador de software mínimo en Rust que carga un modelo OBJ y rasteriza sus triángulos con z-buffer. Preparado para entrega académica.


## Requisitos
- Rust + Cargo

## Ejecución

```bash
cargo run --release
```

## Controles
- S: guardar `screenshot.png`
- ESC: salir



## Estructura
```
assets/
	models/SpaceShip.obj
src/
	main.rs          # bucle principal, viewport y draw de triángulos
	obj.rs           # lector de OBJ (tobj)
	triangle.rs      # rasterización por baricéntricas
	framebuffer.rs   # color buffer + z-buffer
	color.rs, vertex.rs
```

