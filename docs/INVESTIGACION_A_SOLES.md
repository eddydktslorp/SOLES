# De la investigación a SOLES

## Punto de partida

El estudio inicial del 30 de diciembre de 2026 reunió **200 reseñas públicas de Google Play** —25 de 5★ y 25 de 4★ por cada una de las cuatro apps del JSON de origen—, revisó **13 repositorios de referencia** y documentó la oportunidad de una app de finanzas con código disponible, local-first y multidispositivo. El detalle completo, con citas y método, está en `research/estudio_inicial_2026-12-30/`.

Ese estudio utilizó un nombre de trabajo que quedó archivado. **SOLES** es el nombre del producto y del repositorio desde este corte.

## Lo que la evidencia sostenía

1. Las cuatro apps están bien valoradas (4,55–4,93) y tienen millones de descargas. El mercado no tenía un vacío funcional.
2. Las reseñas de 4★ describían fricciones concretas: lentitud tras rediseños, errores de moneda o saldo, exportación limitada, falta de perfiles/metas, publicidad y dependencia de bancos.
3. La oportunidad era una **cuña de confianza**: registro rápido offline, cuentas que cuadran, exportación completa gratuita y sincronización local sin cuenta.
4. Los referentes open source aportaban piezas: Actual Budget (sync local-first y servidor), My Expenses y Money Manager Ex (dominio e importación), ezBookkeeping (importación e i18n), Leftovers (registro rápido). Cashew, Ivy Wallet y BeeCount no eran una base segura por gobernanza, archivado o licencia no OSI.
5. Kalen servía para estudiar outbox, emparejamiento y hub local, pero su licencia PolyForm Noncommercial **no es código abierto**; no se copió código suyo.

## La decisión de producto

SOLES prioriza lo que el usuario necesita para confiar su día a día antes de intentar igualar la lista de funciones de las apps comerciales.

- **Todo gratis:** no hay anuncios ni compras. Las funciones que en otras apps suelen ser de pago (presupuestos, exportación, sincronización, multi-moneda, futuras metas y perfiles) son parte del producto para todos.
- **Dos lenguajes, un contrato:** Rust para el escritorio/hub y Kotlin para Android. Cada plataforma usa su runtime nativo y su UI; comparten modelo de datos, operaciones y protocolo de sincronización.
- **Primero local, después sync:** el libro funciona completo sin red. El hub ordena cambios y puede apagarse sin afectar el registro diario.
- **El nombre:** *SOLES* evoca el sol y los soles peruanos. El sol simboliza claridad y ciclos diarios; el plural conecta con el dinero cotidiano. **Tagline:** «Tu dinero, sin vueltas».
- **La licencia:** PolyForm Noncommercial 1.0.0. El código se puede auditar, usar y mejorar para fines no comerciales, con atribución en NOTICE. La marca se separa de la licencia.

## De la idea al primer corte ejecutable

| Recomendación del estudio | Cómo se materializó en 1.0.0 |
|---|---|
| Libro local exacto | SQLite, enteros de céntimos, saldos derivados, transferencias neutras |
| Registro sin fricción | Botón de nuevo movimiento y formulario con cuenta/categoría preseleccionadas; teclado decimal |
| Multi-moneda sin sorpresas | Totales y presupuestos separados por moneda; no hay conversión implícita |
| Presupuestos y control | Presupuesto mensual por categoría y moneda con progreso y excedente |
| Salida completa | CSV gratis en ambas plataformas; JSON completo en escritorio |
| Sync local propia | Núcleo Rust, hub HTTP con token y cliente Android con outbox/cursor |
| Aprender de OSS, no copiarlo | Se implementó un libro propio; no se reutilizó código de terceros ni de Kalen |
| Validar antes de construir la suite | Se construyó un corte local acotado; las funciones de planificación ampliada siguen condicionadas a validación |

## Lo que sigue siendo una hipótesis

Que haya usuarios dispuestos a cambiar su app actual por SOLES. El código demuestra que la cuña se puede construir; no demuestra adopción. Las entrevistas con 10–12 personas del perfil objetivo y la prueba del primer gasto en menos de 30 segundos siguen siendo la siguiente evidencia necesaria. Las referencias, metodología y límites del estudio están en el archivo de investigación.
