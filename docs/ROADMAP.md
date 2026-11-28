# SafeHalt — hoja de ruta / roadmap

**Estado:** propuesta de desarrollo, 28 de noviembre de 2026. Los hitos se promueven por resultados verificables, no por fecha. La versión base en Python permanece disponible mientras la migración Rust se valida independientemente.

## Visión / Vision

Plataforma libre de seguridad y respuesta local para equipos Linux. Rust será el lenguaje principal; C y C++ podrán emplearse cuando una dependencia madura, una interfaz del sistema o una mejora de rendimiento medida lo justifique.

Open-source Linux endpoint security with adaptive resource use, external reputation, explainable advisory findings and authorized, recoverable protection. Rust-first, with justified native dependencies.

## Hitos

| Hito | Entregables | Condición de salida |
|---|---|---|
| 0.4 Foundation | Base Rust independiente, inventario pasivo, configuración validada, simulación, CI, arquitectura y modelo de seguridad. | Compilar y pasar pruebas de unidades e integración; revisión de alcance y compatibilidad básica. |
| 0.5 Performance | Metodología de calibración por equipo; métricas, presupuesto de recursos y diagnóstico opcional acotado. | Comparar línea base sin SafeHalt, reposo, carga habitual y escenarios controlados; registrar interferencia y límites. |
| 0.6 Detection | Escaneo solicitado por el usuario, integridad y observaciones explicables; evaluar YARA-X y otros motores de análisis. | Pruebas con datos inocuos, corpus legítimo y métricas de falsos positivos; sin ejecución de muestras. |
| 0.7 Reputation | Adaptadores a fuentes externas autorizadas, normalización de resultados, caché mínima, límites y tratamiento de indisponibilidad. | Contratos verificados, cuotas respetadas, sin cargas automáticas de archivos y pruebas de fallos de red con respuestas simuladas. |
| 0.8 Protection & recovery | Diseño y revisión de políticas, autorización explícita, recuperación reversible y pruebas controladas. | Conservar disponibilidad e integridad; probar recuperación antes de habilitar cambios autorizados. |
| 0.9 Integration | Integración, pruebas en distribuciones, empaquetado, documentación y revisión de dependencias. | Matriz Linux documentada, instalación y desinstalación verificadas, revisión de fallos y regresiones. |
| 1.0 Stable | Versión estable y documentada. | Auditoría, compatibilidad y límites publicados, evidencia de fiabilidad, política de actualizaciones. |

## Backlog inicial

| ID | Prioridad | Motor | Tarea | Estado en esta propuesta |
|---|---|---|---|---|
| SH-01 | P0 | SHC | Separar el prototipo Rust del instalador Python. | Incluido |
| SH-02 | P0 | SHC | Establecer compilación y comprobaciones automatizadas. | Workflow propuesto; verificar ejecución |
| SH-03 | P0 | SHC / SRV | Documentar alcance, límites de confianza y recuperación. | Diseño inicial incluido |
| SH-04 | P0 | SPE | Inventario pasivo y métricas iniciales sin umbrales universales. | Incluido; calibración pendiente |
| SH-05 | P1 | SDE / SRE | Modelar evidencia, reputación desconocida y resultados conflictivos. | Simulación incluida |
| SH-06 | P1 | SRE | Verificar términos, privacidad, cuotas y cobertura de los proveedores antes de integrar consultas. | Pendiente |
| SH-07 | P1 | SPE | Medir recursos en equipos modestos y distintos tipos de carga. | Pendiente |
| SH-08 | P1 | SDE | Evaluar motores locales con archivos inocuos y software legítimo. | Pendiente |
| SH-09 | P1 | SRV / SPT | Validar recuperación y revisión de autorización antes de activar cualquier mecanismo real. | Pendiente |
| SH-10 | P2 | SHC | Diseñar asistente CLI/TUI bilingüe, instalación y desinstalación. | Pendiente |

Estas identificaciones son referencias de diseño, no números de issues de GitHub. Crear issues por entregable y milestones cuando se apruebe cada fase, evitando duplicaciones.

## Compatibilidad y medición

Comenzar por Fedora, Ubuntu/Debian y Arch en instalaciones de prueba. Publicar el hardware real y las capacidades detectadas; no inferir compatibilidad a partir del nombre de la distribución. Solo ampliar la matriz con resultados comprobados.

Evaluar inicio del programa, memoria residente, CPU, I/O, latencia, uso de red, estabilidad y falsos positivos. No prometer una cantidad universal de memoria o CPU sin mediciones. Comparar situaciones equivalentes con y sin SafeHalt.

## Reglas de contribución

- Las pruebas iniciales utilizan datos sintéticos, software legítimo y entornos aislados.
- Proteger `main` mediante revisión y comprobaciones antes de fusionar cambios.
- Cada versión debe identificar capacidades reales, experimentales y pendientes.
- Mantener la licencia GPL-3.0-or-later; revisar avisos y licencias de cada dependencia.
- Mantener los límites de [SECURITY.md](../SECURITY.md).
