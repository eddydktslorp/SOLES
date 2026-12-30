# Datos de Hilocuenta

Corte: 30 de diciembre de 2026 (hora de Lima).

- `resenas_200.csv`: las 200 reseñas utilizadas en el análisis (50 por app: 25 de 5★ y 25 de 4★). Texto original; no se corrigieron faltas de ortografía. Se eliminaron nombres e imágenes de perfil.
- `play_raw_anonimizado.json`: misma muestra con todos los campos públicos útiles, también sin nombres ni imágenes de perfil. `review_id` permite trazabilidad; no es una URL permanente de reseña.
- `apps_play.json`: metadatos de la ficha de Google Play (nota, número de valoraciones, descargas, histograma, versión, actualización), capturados con google-play-scraper 1.4.0.
- `benchmark_opensource.csv` / `.json`: 13 repositorios de 12 proyectos, más metadatos de GitHub API. La evaluación de uso y riesgos es una síntesis de README y LICENSE, no una auditoría.
- `codificacion_tematica.csv`: los recuentos temáticos que aparecen en el informe, con denominador e IDs de reseña para comprobarlos.
- `fuentes_originales/analisis_apps_gastos.json`: copia sin cambios del JSON entregado en Downloads.
- `../Hilocuenta_Evidencia.xlsx`: libro con las 200 reseñas filtrables, la muestra, los metadatos de Google Play, el benchmark y el método.

Las fechas de las reseñas se muestran en UTC. La muestra es dirigida (no aleatoria): no sirve para estimar la proporción de quejas en el total de usuarios. El diccionario de campos y el código de citas están en el informe.

Columnas de `resenas_200.csv`: `id_resena`, `app`, `paquete`, `calificacion` (4 o 5), `fecha_utc`, `locale`, `version_app`, `votos_util`, `palabras_texto`, `texto_original`, `respuesta_desarrollador`, `review_id`, `url_ficha`.
