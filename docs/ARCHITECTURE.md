# SafeHalt — arquitectura / architecture

Esta arquitectura es el diseño objetivo. `rust/` contiene solamente la primera base de observación, no una implementación de los seis motores completos.

## Motores y responsabilidades

| Sigla | Engine | Responsabilidad | Estado alpha.2 |
|---|---|---|---|
| SHC | Core | CLI/TUI, configuración, coordinación, diagnóstico y autorizaciones. | CLI y validación preliminares |
| SDE | Detection | Observaciones e informes de amenazas, con evidencias y límites de confianza. | Evaluación sintética (sin escáner) |
| SRE | Reputation | Consultar fuentes externas y mantener una caché limitada de resultados. | Tipos de datos y frescura; sin cliente de red ni persistencia |
| SPT | Protection | Gestión de perfiles de protección local autorizados. | Diseño; sin ejecución |
| SRV | Recovery | Validación y restauración autorizada del estado y los datos. | Diseño; sin restauraciones reales |
| SPE | Performance | Inventario, medición y reparto adaptativo de recursos. | Inventario y muestra pasiva |

Los motores son módulos lógicos; no requieren seis procesos residentes. Comenzar con un paquete Cargo y separar crates cuando existan límites de responsabilidad o necesidades de distribución que lo justifiquen.

## External reputation / reputación externa

El proveedor es externo. La reputación no se infiere localmente a partir del nombre del proceso, un consumo elevado o la ausencia de coincidencias. La consulta deberá ser parte de la evaluación de una observación que se pretenda clasificar como amenaza; para evitar consultas redundantes se podrán reutilizar resultados vigentes. Si falla una consulta o no existe un registro, el resultado es `Unavailable` o `Unknown`, nunca un veredicto malicioso ni benigno.

La futura caché conserva únicamente SHA-256, proveedor, resultado normalizado, fecha de consulta y expiración. No almacena rutas, contenido de archivos, inventario de aplicaciones o bases completas de inteligencia. Las credenciales de servicios deben gestionarse aparte de los resultados de reputación.

Evaluar la documentación y términos de MalwareBazaar, VirusTotal y fuentes oficiales de procedencia. No seleccionar un servicio incompatible con las condiciones de uso, la privacidad o el volumen previsto de consultas. Las consultas por identificador y las cargas de contenido son operaciones distintas: las cargas automáticas quedan excluidas.

## Performance / rendimiento

Separar la observación de las pruebas de esfuerzo y de la evaluación de amenazas. Un alto consumo de CPU, RAM, I/O o red no es por sí solo evidencia de malware. Ejemplos de software legítimo que se deben incluir en pruebas: Lutris, Prism Launcher, Chrome, Wine y aplicaciones de juegos.

La calibración aprende del equipo, no de un límite universal de consumo. Medir primero sin SafeHalt (línea base), luego en reposo, uso normal y con aplicaciones abiertas. Considerar la capacidad disponible, presión de recursos, temperatura y batería. Las pruebas activas de hardware, si se incorporan, serán voluntarias, acotadas y progresivas; componentes ausentes o no observables se omiten o reportan como no disponibles. No confundir capacidad sin usar con permiso para saturar el equipo.

## Dependency strategy / dependencias

El primer paquete Cargo usa solamente la biblioteca estándar. Posteriormente evaluar `clap`, `serde`, `toml`, `tracing`, `sysinfo`, `yara-x`, `reqwest` con `rustls` y `redb` según necesidad comprobada. C/C++ (por ejemplo ClamAV o hwloc) son posibles integraciones, no requisitos obligatorios. Cualquier código nativo requiere una revisión de seguridad, licencias y consumo antes de incluirse.

## Protection and recovery / protección y recuperación

Los perfiles de protección son una parte del diseño, independientes de los informes de detección. Un informe de amenaza no ejecuta operaciones por sí mismo. Las modificaciones del sistema y los datos requieren autorización explícita del propietario, deben tener un alcance delimitado y un proceso de recuperación validado. La política del repositorio excluye activación remota, ejecución encubierta y destrucción de datos o claves.

## Pruebas

Cada módulo nuevo define su contrato, casos de indisponibilidad, invariantes y evidencia de funcionamiento. El código debe mantener activa la separación entre análisis y operaciones con efectos reales. En particular, un fallo de reputación, un consumo elevado o una observación aislada no justifican una medida disruptiva.
