# Privacidad de SOLES

**Resumen:** SOLES guarda tus finanzas en tu propio dispositivo. No hay cuentas de usuario, analítica, anuncios, rastreadores ni venta de datos.

## Qué datos se guardan

- Cuentas, movimientos, categorías (incluidas las propias), presupuestos y metadatos de sincronización (identificador de dispositivo, cursor y cola de cambios) en una base SQLite local.
- En escritorio, las exportaciones CSV/JSON que tú decidas crear, en la carpeta de datos o en `exportaciones/`.
- En Android, las exportaciones CSV se escriben en la carpeta privada de la app y solo salen de ella cuando las compartes con el selector del sistema.

## Red

- **Hub local:** solo se usa cuando tú inicias o sincronizas. El cliente envía tus operaciones pendientes al hub que indiques (por defecto, un equipo de tu red local) y recibe los cambios posteriores al cursor. Esa información viaja por HTTP con un token compartido; todavía no hay TLS. No expongas el hub a Internet.
- **Actualizaciones:** el botón “Buscar actualizaciones en GitHub” abre la página pública de releases en tu navegador. No se envía automáticamente ningún dato de tu libro. No hay comprobación en segundo plano ni instalación automática.
- SOLES no incluye SDK de publicidad, analítica, redes sociales ni servicios de terceros.

## Permisos Android

- `INTERNET`: solo para hablar con el hub local que configures o abrir el enlace de actualizaciones.
- `FileProvider` interno para compartir la exportación CSV; no se pide acceso al almacenamiento externo, contactos, ubicación, SMS ni notificaciones.

## Conservación y borrado

Los datos se quedan en tu dispositivo hasta que borres la base o la carpeta de datos. Eliminar una cuenta o un movimiento crea una lápida versionada para propagar la eliminación a otros dispositivos; no es un borrado seguro del disco. Para una eliminación física completa, borra los archivos de la base en todos los dispositivos y las copias. Las exportaciones CSV/JSON no están cifradas en 1.0.0: protégelas como protegerías cualquier extracto bancario. El actualizador solo se comunica con la API pública de GitHub Releases cuando pulsas «Buscar actualizaciones»; no envía datos financieros.

## Contacto

Para dudas de privacidad, abre un issue en <https://github.com/eddydktslorp/SOLES/issues> sin incluir datos financieros personales. Fecha de esta política: 30 de diciembre de 2026.
