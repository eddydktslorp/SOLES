# Hilocuenta

**Análisis situacional para una app de finanzas personales open source, local-first y multidispositivo.**

Corte de evidencia: **30 de diciembre de 2026, 05:10–05:13 (America/Lima).**

## Empieza por aquí

1. **[Informe situacional completo (PDF)](Informe_situacional_Hilocuenta.pdf)** — 32 páginas, incluye resumen ejecutivo, método, las 200 reseñas analizadas, benchmark open source, estrategia, nombre, arquitectura, FODA, hoja de ruta y fuentes.
2. **[Informe editable (Word)](Informe_situacional_Hilocuenta.docx)** — misma versión para corregir o adaptar.
3. **[Libro de evidencia (Excel)](Hilocuenta_Evidencia.xlsx)** — 6 hojas: inicio, las 200 reseñas filtrables, muestra, fichas de Google Play, benchmark de 13 repositorios y método.
4. **[Reseñas en CSV](datos/resenas_200.csv)** — dato abierto y reutilizable: 200 filas, texto original, estrellas, fecha, versión, respuesta del desarrollador y URL de ficha. Sin nombres ni fotos de perfil.

## Recomendación en una página

**Veredicto: sí, pero como una cuña de confianza; no como un clon funcional.**

- Las cuatro apps del JSON están bien valoradas: **4,91 / 4,93 / 4,82 / 4,55** y tienen entre 1 y 10 M+ de descargas. No existe un vacío de funciones.
- La oportunidad está en **fiabilidad cotidiana y propiedad de los datos**: rapidez de registro, cuentas que cuadran, moneda y fechas sin sorpresas, exportación completa gratuita y sincronización local sin nube.
- Se reunieron **50 reseñas por app (25 de 5★ y 25 de 4★; 200 en total)**. Es una muestra dirigida para escuchar fricciones, no una encuesta representativa. Las 4★ son mucho más informativas que las 5★ en Spendee y Mis Gastos.
- **Referentes open source:** Actual Budget para sync local-first, My Expenses/MMEX para dominio contable, ezBookkeeping para importación e i18n, Leftovers para registro rápido y NVN para Android. Cashew, Ivy y BeeCount no son una base segura por gobernanza, mantenimiento o licencia.
- **Kalen** es una referencia valiosa de arquitectura (outbox, emparejamiento, hub local), pero su licencia **PolyForm Noncommercial 1.0.0 no es código abierto OSI**. No se debe copiar su código a Hilocuenta sin permiso o sin asumir una licencia no comercial.
- **Nombre propuesto: Hilocuenta** — «Tus cuentas, en tus dispositivos». Una búsqueda preliminar no encontró un proyecto exacto con ese nombre; falta la comprobación marcaria formal.
- **Licencia propuesta: AGPL-3.0-or-later** para apps y hub; marca separada.
- **Primer paso:** dos semanas de validación (10–12 entrevistas, prototipo de registro y spike técnico). No construir banca conectada, IA ni hogar compartido en la primera versión.

## Qué hay en cada carpeta

```text
Hilocuenta/
├── Informe_situacional_Hilocuenta.pdf
├── Informe_situacional_Hilocuenta.docx
├── Hilocuenta_Evidencia.xlsx
├── LEEME.md
├── datos/
│   ├── resenas_200.csv
│   ├── play_raw_anonimizado.json
│   ├── apps_play.json
│   ├── benchmark_opensource.csv / .json
│   ├── codificacion_tematica.csv
│   ├── LEEME_DATOS.md
│   └── fuentes_originales/analisis_apps_gastos.json
├── graficos/
│   ├── 01_distribucion_valoraciones.png
│   ├── 02_densidad_resenas_5_estrellas.png
│   └── 03_arquitectura_propuesta.png
└── marca/
    ├── hilocuenta_logo.svg
    ├── hilocuenta_logo.png
    ├── hilocuenta_logo_transparent.png
    ├── hilocuenta_wordmark.png
    └── identidad.md
```

## Alcance y límites

- La muestra de reseñas es **no probabilística y estratificada**: las 25 más recientes de 5★ y de 4★ por app. No sirve para estimar el porcentaje de quejas del total ni para afirmar qué app es «mejor».
- Se usó el locale principal de cada app (es-PE, es-PE, pt-BR y es-PE). Las fechas de las reseñas están en UTC.
- Se leyeron las 200 reseñas; las citas en español conservan el texto original (incluidas faltas). Las de portugués se traducen y se conserva el original en el CSV.
- Los datos de Google Play y GitHub son una fotografía del corte. Las licencias y compatibilidades deben revisarse antes de distribuir código; este informe no es asesoría legal ni auditoría de seguridad.
- **Interpretación de la consigna:** se trabajaron 50 reseñas por app en total —25 de 5★ y 25 de 4★—, no 50 de cada calificación. En total son 200 reseñas.

## Fuentes y reproducibilidad

El anexo A del PDF lista las 25 fuentes con enlaces. Las fuentes primarias son las fichas de Google Play de las cuatro apps, los 13 repositorios de GitHub consultados con su README/LICENSE, el JSON original y la documentación local de Kalen. El detalle de campos y la explicación de límites están en [datos/LEEME_DATOS.md](datos/LEEME_DATOS.md).
