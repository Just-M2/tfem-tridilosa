# TEORÍA COMPLETA DE LA TRIDILOSA: CÁLCULO, DISEÑO Y ANÁLISIS ESTRUCTURAL
**Documento Maestro de Ingeniería para el Sistema TFEM (100% Escritorio: Motor Gráfico en Rust + Motor Numérico en Julia)**

> [!IMPORTANT]
> Este archivo (`.md`) constituye el repositorio central y evolutivo donde se recopila toda la base teórica, matemática, geométrica, constructiva y normativa para el **Cálculo, Diseño y Análisis de la TRIDILOSA**, fundamentado en las obras del **Ing. Heberto Castillo Martínez** (inventor del sistema en 1966 y autor de *Nueva Teoría de las Estructuras* e *Invariantes Estructurales*) y en el manual técnico del **Arq. Javier Castillo Juárez** (*TRIDILOSA, Mis apuntes de trabajo* (Arq. Javier Castillo Juárez)).

---

## ÍNDICE GENERAL

1. [Filosofía y Principio Mecánico de la Tridilosa](#1-filosofía-y-principio-mecánico-de-la-tridilosa)
2. [Anatomía Estructural: Sub-sistemas y Componentes](#2-anatomía-estructural-sub-sistemas-y-componentes)
3. [Geometría Espacial, Tipologías (V, W, X, XX) y Reglas de Modulación](#3-geometría-espacial-tipologías-v-w-x-xx-y-reglas-de-modulación)
4. [Teoría de Cálculo I: Método Simplificado del Ing. Heberto Castillo (HCM)](#4-teoría-de-cálculo-i-método-simplificado-del-ing-heberto-castillo-hcm)
5. [Teoría de Cálculo II: Método Matricial de la Rigidez 3D e Invariantes Estructurales](#5-teoría-de-cálculo-ii-método-matricial-de-la-rigidez-3d-e-invariantes-estructurales)
6. [Teoría de Diseño I: Elementos Metálicos a Tensión y Pandeo a Compresión (Euler / AISC / RCDF)](#6-teoría-de-diseño-i-elementos-metálicos-a-tensión-y-pandeo-a-compresión-euler--aisc--rcdf)
7. [Teoría de Diseño II: Dovelas de Concreto, Conectores e Inercia Compuesta (Teorema de Steiner)](#7-teoría-de-diseño-ii-dovelas-de-concreto-conectores-e-inercia-compuesta-teorema-de-steiner)
8. [Teoría de Diseño III: Placas de Unión (Nodos), Soldadura y Descuento Real de Corte](#8-teoría-de-diseño-iii-placas-de-unión-nodos-soldadura-y-descuento-real-de-corte)
9. [Estados Límite de Servicio (Flechas y Vibraciones) y Análisis Sísmico Estático](#9-estados-límite-de-servicio-flechas-y-vibraciones-y-análisis-sísmico-estático)
10. [Cuantificación Paramétrica (BOM), Desperdicios y Criterios Constructivos](#10-cuantificación-paramétrica-bom-desperdicios-y-criterios-constructivos)

---

## 1. Filosofía y Principio Mecánico de la Tridilosa

### 1.1 El Problema del Concreto Agrietado en Losas Tradicionales
En el diseño clásico del concreto reforzado sometido a flexión, toda la masa de concreto ubicada debajo del eje neutro (en la zona de tracción) se agrieta y **no aporta resistencia estructural**, funcionando únicamente como recubrimiento del acero de refuerzo y añadiendo una carga muerta parásita que representa aproximadamente el **66% del peso total de la losa o trabe**.

### 1.2 La Solución Racional de Heberto Castillo (1966)
El Ing. Heberto Castillo Martínez ideó y patentó en 1966 la **Tridilosa**: un sistema estructural mixto tridimensional de **acero y concreto** donde se elimina el concreto agrietado de relleno (sustituyéndolo por aire) y se obliga a cada material a trabajar bajo las condiciones mecánicas más elementales y eficientes (**fuerzas axiales puras de tensión y compresión**):

1. **Flexión (Momento Flexionante $M$):**
   - El par interno de flexión se descompone en dos fuerzas horizontales opuestas separadas por un brazo de palanca óptimo igual al peralte $H$:
     $$F = \frac{M}{H}$$
   - **Compresión por Flexión:** Es absorbida íntegramente por una **losa delgada de concreto** en la capa superior (o en la capa inferior cuando ocurre **inversión de momentos** en apoyos continuos, capiteles o volados). A diferencia de una viga maciza donde el esfuerzo varía linealmente con la profundidad, en la delgada capa de concreto de la Tridilosa el esfuerzo de compresión trabaja de forma prácticamente **constante y uniforme** en toda su sección rectangular, aprovechando el concreto al **100%**.
   - **Tensión por Flexión:** Es absorbida exclusivamente por las barras o perfiles de **acero** del lecho inferior (o del lecho superior en zonas de momento negativo).
2. **Cortante ($V$):**
   - La fuerza cortante vertical es absorbida por **diagonales espaciales de acero** (no contenidas en planos verticales, formando pirámides llamadas coloquialmente *"piñas"*) que conectan ambos lechos trabajando únicamente a **tensión y compresión axial pura** de forma alternada.
3. **Torsión ($T$):**
   - Debido a la gran rigidez bidireccional de la armadura espacial ($I_y \approx I_x$), la torsión actúa únicamente en **forma secundaria** y es absorbida por el **armado transversal** (que cierra los módulos como estribos) y por la membrana de concreto.
4. **Alta Hiperestaticidad y Redistribución de Esfuerzos:**
   - En su obra *Nueva Teoría de las Estructuras*, Heberto Castillo demostró que en una estructura articulada hiperestática, **a medida que aumenta su grado de hiperestaticidad interna o externa, los esfuerzos en las barras tienden a un valor promedio fijo**, disminuyendo el consumo de material y otorgando una enorme reserva de seguridad: mientras que en una estructura isostática la falla de una barra provoca el colapso inmediato, en la Tridilosa la falla local de un elemento produce una **redistribución automática de esfuerzos** hacia las barras vecinas subsistiendo el equilibrio.

---

## 2. Anatomía Estructural: Sub-sistemas y Componentes

El sistema Tridilosa no es una simple malla espacial homogénea con una capa de concreto encima; en edificaciones, naves y puentes se estructura jerárquicamente en cuatro sub-sistemas:

### 2.1 Tridicapiteles (Ábacos Espaciales sobre Columnas)
* Se ubican en la intersección con las columnas o apoyos puntuales, donde los **momentos negativos** y los **esfuerzos cortantes por penetración (punzonamiento)** alcanzan sus valores máximos.
* **Configuración:** Llevan concreto tanto en la capa superior como en la **capa inferior** (por inversión de momentos). Cuando el cortante es sumamente elevado, en lugar de emplear diagonales metálicas excesivamente robustas, **la zona del Tridicapitel se maciza parcial o totalmente con concreto**.

### 2.2 Triditrabes (Trabes Anchas Espaciales)
* Conectan los Tridicapiteles entre sí formando junto con las columnas una **estructura reticular de marcos** (analizable por métodos matriciales, Invariantes Estructurales, Cross o Kani).
* **Configuración:** Suelen proyectarse en geometría **W**, **X** o **XX**. Con frecuencia llevan una capa de concreto en la parte inferior además de la superior para **multiplicar su momento de inercia ($I_x$)** y eliminar vibraciones u oscilaciones excesivas (como en puentes de grandes claros).

### 2.3 Tridilosa Tapa (Tableros de Entrepiso o Cubierta)
* Es el tablero que queda perimetralmente apoyado sobre cuatro **Triditrabes** (o apoyado en un solo sentido entre dos trabes).
* **Principio de Viga Gerber:** Heberto Castillo disponía la conexión del tablero tapa hacia las Triditrabes ubicando articulaciones en los puntos de inflexión (principio de las **vigas Gerber**, 1878). Diseñada correctamente, la Tridilosa tapa **no transmite momentos flexionantes ni torsión a las Triditrabes, sino únicamente cargas puntuales verticales**, logrando que las zonas de trabajo queden geométrica y estáticamente definidas con total exactitud.
* **Dovela de Concreto:** La capa de concreto superior trabaja como **dovela** perimetralmente apoyada dentro de cada módulo cuadrado o rectangular, lo que permite que el cimbrado y el colado puedan realizarse por partes y en diferentes etapas sin requerir un colado monolítico continuo.

### 2.4 Riostras Espaciales y Atiesadores de Borde
* **Riostras:** En puentes vehiculares o naves con trabes alternadas, las Triditrabes principales se ligan transversalmente mediante *"piñas alternadas"* (riostras espaciales) para rigidizar el conjunto y evitar el **"efecto de tecla de piano"** (deflexión diferencial entre trabes adyacentes ante cargas móviles).
* **Atiesadores Verticales (`v`):** En los extremos laterales de las estructuras (y en configuraciones `X` y `2X`) se colocan barras verticales cerrando el cajón espacial como los estribos de una viga para impedir la inestabilidad lateral o cinemática de borde.

---

## 3. Geometría Espacial, Tipologías (`V`, `W`, `X`, `XX`) y Reglas de Modulación

### 3.1 Tipologías de Configuración Geométrica
1. **Tridilosa en V (Hacia abajo o hacia arriba — 1 Lecho):**
   - Formada por pirámides de base rectangular o cuadrada cuyos vértices inferiores se unen mediante un cordón longitudinal y transversal desfasado medio módulo respecto a la malla superior.
   - Una celda unitaria o sección transversal simple en `V` tiene **2 ramas superiores**, **1 rama inferior** y **4 diagonales por pirámide** (2 diagonales toman el cortante en cada dirección principal).
   - *Nota constructiva:* En una trabe aislada de un solo módulo en `V`, el cordón inferior es una sola línea de nodos, por lo que no permite alojar una franja ancha de concreto inferior (su centro de gravedad queda muy cerca de la losa superior y su inercia es menor).
2. **Tridilosa en W (1 Lecho de Doble Celda):**
   - Consta de **3 ramas longitudinales superiores**, **2 ramas longitudinales inferiores** y **8 diagonales por módulo longitudinal** (4 diagonales trabajan a tensión y 4 a compresión en cada sección).
   - Al contar con 2 ramas inferiores paralelas, **sí permite incorporar concreto en la zona inferior**, incrementando el momento de inercia más de $10\times$ respecto a la sección en `V`.
3. **Tridilosa en X (1, 2, 3 o más Lechos):**
   - Las diagonales se intersectan en un nodo central intermedio (*piña central* a mitad del peralte, $z = H/2$) o en varios niveles de lechos superpuestos.
   - Tanto el lecho superior como el lecho inferior forman mallas completas alineadas verticalmente, permitiendo colocar concreto arriba y abajo con máxima eficiencia.
   - **Efecto de aumentar el número de lechos ($N_{\text{lechos}}$):**
     - Para un mismo peralte total $H$, el peralte de cada sub-lecho es $h_i = H / N_{\text{lechos}}$.
     - El número de diagonales que resisten el cortante se multiplica por $N_{\text{lechos}}$, **dividiendo la fuerza cortante por diagonal entre $N_{\text{lechos}}$** (en `X` de 2 lechos, cada diagonal recibe la mitad del cortante).
     - La longitud de cada diagonal se reduce a la mitad, disminuyendo drásticamente su relación de esbeltez $KL/r$ y elevando exponencialmente su resistencia al pandeo por compresión.
4. **Tridilosa en XX (Doble X):**
   - Emplea múltiples ramas y lechos entrelazados para grandes claros, trabes principales de edificios altos (como la Torre Chapultepec) o puentes carreteros/ferrocarrileros.

---

### 3.2 Las 7 Reglas de Oro de Dimensionamiento y Modulación (Cuadernos Tres y Cinco)

Todo diseño en **TFEM** verifica automáticamente estas siete reglas fundamentales:

1. **Regla del Peralte Óptimo ($H$):**
   $$\frac{L}{12} \le H \le \frac{L}{10} \quad (\text{Rango óptimo de eficiencia, rigidez y economía})$$
   - Puede llegar a $L/8$ en cargas muy pesadas o reducirse hasta un límite extremo de $L/20$ si el proyecto arquitectónico lo exige y cumple por flecha, sabiendo que **reducir el peralte incrementa geométricamente el consumo de acero horizontal y la deflexión** (como se demuestra en el estudio paramétrico del Cuaderno Diez para claros de $6\times 6\text{ m}$ con peraltes de $30, 50, 60, 75\text{ y }100\text{ cm}$).
2. **Regla de Jerarquía de Peraltes:**
   $$H_{\text{Tablero Tapa}} \le H_{\text{Triditrabe}} \le H_{\text{Tridicapitel}}$$
   *(Los tableros nunca deben tener mayor peralte que las Triditrabes ni que los Tridicapiteles que los soportan).*
3. **Regla de Modulación Ortogonal para Barras Iguales ($\sqrt{2}$):**
   Para que todas las barras longitudinales ($LM$), transversales ($AM$) y diagonales ($L_d$) tengan **exactamente la misma longitud teórica** ($LM = AM = L_d$), facilitando la fabricación industrial en serie y usando una sola tabla de capacidades:
   $$LM = AM = \sqrt{2} \cdot h_{\text{lecho}} \approx 1.4142 \cdot h_{\text{lecho}} \quad \Longleftrightarrow \quad h_{\text{lecho}} = \frac{\sqrt{2}}{2} \cdot LM \approx 0.7071 \cdot LM$$
   *(Por ejemplo: para un módulo de $LM = AM = 1.00\text{ m}$, el peralte ideal de 1 lecho es $H = 0.7071\text{ m} \approx 0.70\text{ m}$, resultando en diagonales de $1.00\text{ m}$ a $45^\circ$ en proyección espacial).*
4. **Regla de Proporción en Planta del Módulo ($LM / AM$):**
   - En tableros tapa (donde el concreto trabaja como dovela perimetralmente apoyada):
     $$1.0 \le \frac{LM}{AM} \le 2.5$$
   - En Triditrabes: el módulo **nunca debe ser más ancho que largo** ($AM \le LM$).
5. **Regla de la Secante Máxima ($\sec\theta \le 1.5$):**
   Dada la longitud teórica de la diagonal en un lecho de altura $h$:
   $$L_d = \sqrt{\left(\frac{LM}{2}\right)^2 + \left(\frac{AM}{2}\right)^2 + h^2}$$
   Se define la **secante** como:
   $$\sec\theta = \frac{L_d}{h}$$
   **Restricción obligatoria:**
   $$\sec\theta = \frac{L_d}{h} \le 1.50$$
   *(Si $L_d / h > 1.50$, la diagonal queda demasiado tendida/horizontal, amplificando excesivamente la fuerza axial por cortante y volviéndose ineficiente).*
6. **Regla de Espesores Mínimos de Concreto ($t_c$) y Resistencia ($f'_c$):**
   - Resistencia mínima del concreto: $f'_c \ge 200\text{–}250\text{ kg/cm}^2$.
   - Espesor mínimo en edificaciones (entrepisos y cubiertas): $t_c \ge 5\text{ cm}$ (comúnmente $5\text{ a }7.5\text{ cm}$; mínimo absoluto de $3\text{ cm}$ sólo en cubiertas ligeras).
   - Espesor en puentes peatonales: $t_c \ge 10\text{ cm}$.
   - Espesor en puentes vehiculares y ferroviarios: $t_c \in [15\text{ cm},\, 35\text{ cm}]$.
   - Armado por temperatura obligatorio en todos los módulos: malla electrosoldada `6x6 - 10/10` o varilla de $5/16"$ ($7.94\text{ mm}$) integrada al cordón superior.
7. **Regla de Separación para Soldadura en Nodos:**
   - La separación libre mínima entre los extremos de las diagonales sobre la placa de unión debe permitir alojar el electrodo de soldadura: nunca menor a **$1/8"$ ($3.175\text{ mm}$)** en losas/cubiertas para edificación, ni menor a **$3/16"$ ($4.7625\text{ mm}$)** en puentes.

---

## 4. Teoría de Cálculo I: Método Simplificado del Ing. Heberto Castillo (HCM)

Antes de la masificación de las computadoras personales, resolver manualmente un sistema de cientos de ecuaciones simultáneas para cada losa era imposible. El Ing. Heberto Castillo demostró teórica y experimentalmente (mediante su teoría de *Invariantes Estructurales* y pruebas de carga a escala real desde 1965 en Sosa Texcoco hasta puentes con camiones de 236 toneladas) que **una Tridilosa bien modulada se comporta globalmente con extraordinaria similitud a una viga o losa continua**, permitiendo calcular sus fuerzas axiales a partir de los diagramas clásicos de Fuerza Cortante $V(x)$ y Momento Flexionante $M(x)$.

### 4.1 Fórmulas de Cortante y Momento según Condición de Apoyo (Cuaderno Cuatro)
Para una franja o Triditrabe de claro $L$ sometida a una carga uniformemente distribuida $w$ (en $\text{ton/m}$ o $\text{kg/m}$, donde $W = w L$):

| Condición de Apoyo | Reacciones en Apoyos | Cortante Máximo ($V_{\max}$) | Momento en Apoyo ($M_{\text{apoyo}}$) | Momento Positivo Máximo ($M_{\max}^+$) |
| :--- | :--- | :--- | :--- | :--- |
| **1. Simplemente Apoyada (Articulada-Articulada)** | $R_A = R_B = \frac{wL}{2}$ | $V(x) = w\left(\frac{L}{2} - x\right)$<br>$V_{\max} = \frac{wL}{2}$ | $0$ | $M(x) = \frac{wx}{2}(L - x)$<br>$M_{\max} = \frac{wL^2}{8}$ (en $x = \frac{L}{2}$) |
| **2. Apoyada en un Extremo y Empotrada en el Otro** | $R_A = \frac{3wL}{8}$<br>$R_B = \frac{5wL}{8}$ | $V_B = \frac{5wL}{8}$ | $M_B^- = -\frac{wL^2}{8}$ | $M_{\max}^+ = \frac{9wL^2}{128}$ (a $\frac{3}{8}L$ del apoyo simple) |
| **3. Doblemente Empotrada (Continua)** | $R_A = R_B = \frac{wL}{2}$ | $V_{\max} = \frac{wL}{2}$ | $M_A^- = M_B^- = -\frac{wL^2}{12}$ | $M_{\max}^+ = \frac{wL^2}{24}$ (puntos de inflexión a $0.21L$) |

### 4.2 Cálculo de Fuerzas Axiales en las Diagonales ($V_P$)
En cada coordenada nodal $x_k$ (desde el apoyo $x=0$ hasta $x=L$), se evalúa el cortante $V(x_k)$.
Si en la sección transversal del módulo concurren $n_d$ diagonales que toman el cortante en esa dirección (por ejemplo: $n_d = 2$ en una Triditrabe en `V` de 1 módulo de ancho; $n_d = 4$ en una Triditrabe en `W` de 2 módulos de ancho; y el doble si es en `X` de 2 lechos), la fuerza axial $V_P$ en cada pieza diagonal es:

$$V_P(x_k) = \frac{|V(x_k)|}{n_d} \cdot \sec\theta = \frac{|V(x_k)|}{n_d} \cdot \frac{L_d}{h_{\text{lecho}}}$$

* **Asignación Tensión vs. Compresión y Regla de Vaciado de Armado (Cuaderno Cinco, págs. 74–75 y 86):**
  - En cada módulo, la mitad de las diagonales trabajan a **compresión ($C$)** y la otra mitad a **tensión ($T$)**, alternándose en sentido del apoyo hacia el centro del claro (al cruzar el punto donde $V(x)=0$, el sentido de tensión y compresión se invierte por simetría).
  - Para vaciar el armado del apoyo hacia el centro del claro (nodos $0, 1, \dots, N/2$), se colocan los perfiles requeridos del esfuerzo mayor (en el apoyo) al menor (en el centro), **eliminando el valor menor del centro** cuando el número de módulos es par (p. ej. 10 módulos).
  - En trabes con **volados** (inversión de momentos y cortantes), en el apoyo se repite el elemento diagonal más esforzado (a compresión).

### 4.3 Cálculo de Fuerzas Axiales en el Cordón Inferior y Superior ($F_R$)
A partir del momento flexionante $M(x_k)$ en cada coordenada nodal $x_k$, la fuerza horizontal total del par interno es:

$$F(x_k) = \frac{M(x_k)}{H}$$

1. **Cordón Longitudinal Inferior (Tensión cuando $M > 0$):**
   Si la estructura cuenta con $n_{\text{ramas, inf}}$ ramas longitudinales inferiores ($1$ en `V`, $2$ en `W`, $N_y + 1$ en `X`), la fuerza axial por rama es:
   $$F_{R,\text{inf}}(x_k) = \frac{F(x_k)}{n_{\text{ramas, inf}}} = \frac{M(x_k)}{H \cdot n_{\text{ramas, inf}}}$$
   - El área de acero requerida a tensión por rama (en diseño elástico ASD con $F_t = 0.60 F_y$) es:
     $$A_{S,R}(x_k) = \frac{F_{R,\text{inf}}(x_k)}{0.60 F_y}$$
   - **Regla de colocación en los módulos (Cuaderno Cinco, págs. 79, 88–89):**
     - Si el número de módulos $N_x$ es **par** (ej. 10 módulos): para el cordón inferior en `V` se eliminan los valores extremos $x_0 = 0$ y $x_{N_x} = L$ (donde $M=0$) y se colocan los $N_x - 1$ perfiles restantes en orden simétrico hacia el centro; si es en `X` o `XX`, se repite el elemento central mayor.
     - Si el número de módulos $N_x$ es **impar** (ej. 11 módulos): se comienza ubicando la barra longitudinal central y se avanza simétricamente hacia los apoyos, eliminando las dos primeras barras de menor requerimiento en los extremos.

2. **Cordón Longitudinal Superior (Compresión cuando $M > 0$):**
   - **Distribución entre Ramas Centrales y Laterales (Cuaderno Nueve, pág. 177):**
     En una trabe o tablero con $N_y$ módulos de ancho existen $N_y + 1$ cuerdas longitudinales superiores: $2$ ramas laterales de borde (a las que llegan sólo 2 diagonales por nodo) y $N_y - 1$ ramas centrales (a las que llegan 4 diagonales por nodo). Por tanto, **cada rama central toma el doble de fuerza que una rama lateral**:
     $$F_{\text{central}}(x_k) = \frac{F(x_k)}{N_y}, \qquad F_{\text{lateral}}(x_k) = \frac{F(x_k)}{2 N_y}$$
   - **Criterio de Colaboración del Concreto (Cuaderno Cinco, pág. 82):**
     - Si la estructura trabaja como **Tridimensional pura (sin concreto)**, las barras del cordón superior se diseñan como columnas a compresión para soportar el $100\%$ de $F_{R,\text{sup}}(x_k)$.
     - Si trabaja como **Tridilosa (con capa de concreto integrada)** y no hay inversión de momentos, la compresión por cargas de servicio ($CM + CV$) la absorbe sobradamente la dovela de concreto. El perfil de acero del cordón superior se diseña **únicamente para no pandearse durante la etapa de montaje y colado** (soportando el peso propio de la estructura metálica, el concreto fresco y los trabajadores, o apoyándose en puntales provisionales durante el fraguado).

### 4.4 Diseño de Tableros Apoyados Perimetralmente o en Un Sentido (Cuaderno Cinco, págs. 118–120)
* **Tablero apoyado en un solo sentido (sobre 2 Triditrabes opuestas):** Trabaja como una colección de vigas paralelas independientes en el único sentido de apoyo (resultando mucho más ligero si se apoya para trabajar en el sentido corto).
* **Tablero apoyado perimetralmente en sus 4 lados (relación $L_{\text{largo}} / L_{\text{corto}} \le 2.0$):**
  1. Se calcula y diseña el armado tomando **siempre el Lado Corto ($L_C$)**.
  2. Se enumeran los módulos del apoyo hacia el centro ($1, 2, 3, \dots, k$).
  3. En un tablero cuadrado ($L_x = L_y$), el mismo patrón de armado se coloca ortogonalmente en ambas direcciones.
  4. En un tablero rectangular ($L_{\text{largo}} > L_{\text{corto}}$), el patrón calculado para el sentido corto se repite perpendicularmente desde los bordes cortos hacia adentro **únicamente hasta llegar al vértice del triángulo imaginario a $45^\circ$** donde se intersectan las bandas tributarias; en la franja central restante domina el trabajo en la dirección corta.

---

## 5. Teoría de Cálculo II: Método Matricial de la Rigidez 3D e Invariantes Estructurales

### 5.1 Planteamiento Matricial Exacto en el Espacio ($\mathbb{R}^3$)
Para el análisis exacto de cualquier configuración de Tridilosa (incluyendo tableros apoyados sólo en 4 columnas de esquina, aberturas para domos, volados asimétricos, interacción Tridicapitel–Triditrabe–Tablero y cargas sísmicas), el motor en **Julia** resuelve el sistema hiperestático espacial por el **Método Matricial de la Rigidez** (Cuaderno Nueve, pág. 173):

Sea una estructura con $N_{\text{nudos}}$ nudos en el espacio tridimensional:
- En el modelo de **armadura espacial (barras articuladas)**, cada nudo posee $3$ grados de libertad traslacionales $(u_x, u_y, u_z)$, dando un total de $3 N_{\text{nudos}}$ grados de libertad.
- Si existen $N_{\text{rest}}$ componentes de apoyo restringidas, el número de incógnitas cinemáticas activas es:
  $$N_{\text{DOF}} = 3 N_{\text{nudos}} - N_{\text{rest}}$$
  *(Ejemplo clásico del Cuaderno Nueve: $53$ nudos $\times 3 = 159$ grados de libertad totales; con $3$ nudos apoyados en cada extremo $= 6 \times 3 = 18$ restricciones, resultan $141$ grados de libertad y una matriz de rigidez de $141 \times 141$ para $160$ barras).*

#### Secuencia Matricial de Resolución (Notación de Heberto / Javier Castillo):
1. **Ecuación Global de Equilibrio:**
   $$P = S \cdot d \quad \Longrightarrow \quad d = S^{-1} \cdot P$$
   donde $P$ es el vector global de fuerzas nodales aplicadas, $S$ (o $[K]$) es la matriz de rigidez global ensamblada de toda la estructura y $d$ es el vector de desplazamientos nodales globales desconocidos.
2. **Transformación a Desplazamientos Locales de cada Barra ($e$):**
   Para cada elemento $e$ que conecta el nudo $i(x_i, y_i, z_i)$ con el nudo $j(x_j, y_j, z_j)$, con longitud $L = \sqrt{\Delta x^2 + \Delta y^2 + \Delta z^2}$ y cosenos directores $(c_x, c_y, c_z) = (\Delta x/L, \Delta y/L, \Delta z/L)$:
   $$u = T \cdot v$$
   donde $v = [u_{xi}, u_{yi}, u_{zi}, u_{xj}, u_{yj}, u_{zj}]^T$ es el vector de desplazamientos globales de los extremos de la barra y $T$ es la matriz de transformación del elemento:
   $$T = \begin{bmatrix} c_x & c_y & c_z & 0 & 0 & 0 \\ 0 & 0 & 0 & c_x & c_y & c_z \end{bmatrix}$$
3. **Fuerzas Internas Locales ($Q$) y Globales ($F$) del Elemento:**
   $$Q = k \cdot u, \qquad \text{con } k = \frac{EA}{L}\begin{bmatrix} 1 & -1 \\ -1 & 1 \end{bmatrix}$$
   $$F = T^T \cdot Q, \qquad k_{\text{global}}^{(e)} = T^T k T$$

### 5.2 Comportamiento Real en Apoyo Perimetral vs. Apoyo en 4 Puntos (Cuaderno Cinco, págs. 121–131)
El análisis matricial de un tablero cuadrado de $10 \times 10\text{ m}$ ($10 \times 10$ módulos, $H = 0.71\text{ m}$, barras de $1.00\text{ m}$, carga total $W = 100\text{ ton}$) revela diferencias fundamentales según la condición de apoyo:

| Parámetro Mecánico (Tablero $10\times 10\text{ m}$, $100\text{ ton}$) | Apoyo Perimetral (4 Bordes) | Apoyo en 4 Puntos (Esquinas) | Implicación para el Diseño |
| :--- | :--- | :--- | :--- |
| **Reacciones Verticales en Apoyos** | Distribuidas ($1.69\text{ a }3.77\text{ ton}$ en bordes; leve inversión $-1.20\text{ ton}$ en esquina exacta) | Concentradas ($25.00\text{ ton}$ en cada una de las 4 esquinas) | En 4 apoyos se requiere obligatoriamente **Tridicapitel** para resistir el enorme cortante concentrado. |
| **Porcentaje de Diagonales a Tensión vs. Compresión** | **$55\%$ a Tensión** / $45\%$ a Compresión | $36.5\%$ a Tensión / **$63.5\%$ a Compresión** | Como el acero es mucho más eficiente a tensión que a compresión (sin pandeo), el apoyo perimetral produce una losa mucho más ligera. |
| **Magnitud de Cortante en Eje de Apoyo** | Uniforme y bajo ($2.31\text{ a }3.03\text{ ton}$) | Se dispara en las esquinas hasta **$34.90\text{ ton}$** | Cuando sólo existen 4 columnas, el tablero debe bordearse con **Triditrabes perimetrales** que simulen el apoyo continuo para el tablero central. |
| **Fuerza Horizontal en Cordón Inferior** | Máximo central de $9.74\text{ ton}$ ($1.28\text{ ton}$ en borde) | Se dispara en la franja de ejes de columnas hasta **$33.93\text{ ton}$** ($6.83\text{ ton}$ al centro) | Justifica concentrar el acero e inercia en las franjas de **Triditrabes** entre columnas. |
| **Fuerza Horizontal en Cordón Superior** | Compresión central ($-3.52\text{ ton}$), pero aparece una **franja de tensión perimetral** ($+1.71\text{ a }+5.62\text{ ton}$) | Compresión central ($-13.64\text{ ton}$), e intensa **tensión en las esquinas superiores** ($+24.83\text{ ton}$) | Confirma por qué la losa de concreto superior requiere siempre acero de refuerzo / malla continua para absorber las tensiones locales de borde y esquina. |

### 5.3 Convergencia entre el Método HCM y la Matriz de Rigidez (Cuaderno Nueve, págs. 175–177)
En el estudio comparativo del Cuaderno Nueve (Tridilosa en `W` de $10\text{ m} \times 1\text{ m}$, $H=0.70\text{ m}$):
- En los módulos de **mayor solicitud** (módulos 1 y 2 junto al apoyo para diagonales, y módulos centrales 4 y 5 para cordones), la diferencia entre el Método Simplificado HCM y la Matriz de Rigidez 3D es sumamente pequeña (**$0.48\%$ a $0.98\%$ en las diagonales críticas del apoyo**, y **$\sim 9\%$ en el cordón inferior**).
- Aunque porcentualmente la diferencia parece mayor en las barras con esfuerzos cercanos a cero (centro del claro para cortante), **dichas barras quedan gobernadas por el perfil mínimo comercial que pasa por esbeltez**, dando como resultado **exactamente la misma selección de perfiles comerciales** en ambos métodos (`PTR 1a`, `PTR 1.5a`, `PTR 2a`).

---

## 6. Teoría de Diseño I: Elementos Metálicos a Tensión y Pandeo a Compresión (Euler / AISC / RCDF)

Dado que todas las piezas de una Tridilosa trabajan a esfuerzo normal directo y sus uniones se consideran articuladas para fines de diseño seguro (con factor de longitud efectiva $K = 1.0$), cada barra se verifica bajo las normas **AISC (ASD)** y **NTC-RCDF**:

### 6.1 Diseño a Tensión Axial
* **Esfuerzo permisible a tracción ($F_t$):**
  Con factor de seguridad $\Omega_t = 1.67$:
  $$F_t = \frac{F_y}{\Omega_t} = 0.60 F_y$$
  - Para acero estructural **ASTM A-36** ($F_y = 2,530\text{ kg/cm}^2$):
    $$F_t = 0.60 \times 2,530 = \mathbf{1,518\text{ kg/cm}^2}$$
  - Para acero de refuerzo **AR-42** ($F_y = 4,200\text{ kg/cm}^2$):
    $$F_t = 0.60 \times 4,200 = \mathbf{2,520\text{ kg/cm}^2}$$
* **Capacidad admisible a tensión ($R_t$) y Área requerida ($A_s$):**
  $$R_t = F_t \cdot A_g, \qquad A_{s,\text{req}} = \frac{P_t}{F_t}$$
* **Relación de esbeltez máxima a tensión ($KL/r$):**
  - Miembros principales rígidos (ángulos, PTR, tubos): $\frac{KL}{r} \le 240$ (hasta $300$ en secundarios).
  - Tensores de **varilla redonda**: **sin límite de esbeltez** (trabajan exclusivamente a tracción).

### 6.2 Diseño a Compresión Axial y Pandeo (Fórmulas de Leonhard Euler y AISC)
* **Radio de giro mínimo y esbeltez efectiva:**
  $$r = \sqrt{\frac{I_{\min}}{A}}, \qquad \lambda = \frac{KL}{r}$$
  - **Valores de $K$ (Factor de longitud efectiva, Cuaderno Cinco, pág. 66):**
    - Empotrado–Empotrado: $K_{\text{teórico}} = 0.50$, $K_{\text{diseño}} = 0.65$.
    - Empotrado–Articulado: $K_{\text{teórico}} = 0.70$, $K_{\text{diseño}} = 0.80$.
    - **Articulado–Articulado (Condición de diseño para diagonales y barras de Tridilosa):** $K_{\text{teórico}} = 1.00$, **$K_{\text{diseño}} = 1.00$**.
* **Límite de Esbeltez Máxima a Compresión (RCDF):**
  $$\frac{KL}{r} \le 200 \quad (\text{Se recomienda } \frac{KL}{r} \le 120 \text{ para evitar efectos de 2º orden y vibraciones})$$
  *(Si un perfil presenta $KL/r > 200$ para la longitud del módulo, su capacidad a compresión es **cero** y se descarta automáticamente).*
* **Relación de Esbeltez de Transición ($C_c$):**
  Define la frontera entre el pandeo inelástico (columnas cortas/intermedias) y el pandeo elástico de Euler (columnas largas):
  $$C_c = \sqrt{\frac{2\pi^2 E}{F_y}}$$
  Con $E = 2,039,000\text{ kg/cm}^2$:
  - Para Acero **A-36** ($F_y = 2,530\text{ kg/cm}^2$): **$C_c = 126.1$**
  - Para Acero **Grado 50** ($F_y = 3,515\text{ kg/cm}^2$): **$C_c = 107.0$**
* **Cálculo del Esfuerzo Admisible a Compresión ($F_a$):**
  1. **Si $\frac{KL}{r} < C_c$ (Columna Intermedia — Pandeo Inelástico AISC):**
     $$F_a = \frac{\left[1 - \frac{(KL/r)^2}{2 C_c^2}\right] F_y}{\frac{5}{3} + \frac{3(KL/r)}{8 C_c} - \frac{(KL/r)^3}{8 C_c^3}}$$
     *(Donde el denominador es el factor de seguridad variable de $\frac{5}{3} = 1.67$ para $KL/r=0$ hasta $\frac{23}{12} = 1.92$ para $KL/r = C_c$).*
  2. **Si $\frac{KL}{r} \ge C_c$ (Columna Larga — Pandeo Elástico de Euler con $FS = 23/12$):**
     $$F_a = \frac{12\pi^2 E}{23 (KL/r)^2}$$
  3. **Amplificación para Miembros Secundarios con $L/r > 120$ ($F_{as}$):**
     $$F_{as} = \frac{F_a}{1.6 - \frac{L}{200 r}}$$
* **Capacidad Admisible de la Barra a Compresión ($R_c$):**
  $$R_c = F_a \cdot A_g$$

---

## 7. Teoría de Diseño II: Dovelas de Concreto, Conectores e Inercia Compuesta (Teorema de Steiner)

### 7.1 Capacidad Última de la Losa (Dovela) de Concreto a Compresión (Cuaderno Cinco, pág. 106)
Dado que el módulo de elasticidad del concreto varía con la magnitud y duración de las cargas, Heberto Castillo estableció evaluar la capacidad de la dovela de concreto en el estado límite de resistencia última mediante la ecuación de bloque comprimido:

$$P_{u,\text{dovela}} = 0.85 f'_c (A_g - A_{st}) + F_y A_{st}$$

donde:
- $f'_c$: Esfuerzo especificado de compresión del concreto ($\ge 200\text{–}250\text{ kg/cm}^2$).
- $A_g$: Área bruta transversal de la franja o dovela de concreto ($b \cdot t_c$).
- $A_{st}$: Área total del acero de refuerzo longitudinal contenido en la capa.
- $F_y$: Esfuerzo de fluencia del acero longitudinal.

### 7.2 Conectores de Cortante (Integración Acero–Concreto)
Para que la losa de concreto y la estructura espacial trabajen como **una sola sección compuesta (Tridilosa)** y no como dos losas independientes superpuestas:
- Si la cimbra queda ahogada debajo del cordón superior (permitiendo que el concreto envuelva directamente los perfiles y nodos superiores), la adherencia y el tope mecánico con los nodos integran la dovela automáticamente.
- Si se coloca una cimbra sobre el cordón superior (por ejemplo, lámina *Losacero* o cimbra corrida de madera *Macopan* de $6\text{ mm}$ sobre las cuerdas), **es obligatorio soldar conectores de cortante en todos los nodos de los módulos** (por ejemplo, ángulos de acero A-36 de $3/4" \times 1/8"$ y $35\text{ mm}$ de altura, o pernos Nelson).

### 7.3 Cálculo del Momento de Inercia Compuesto ($I_x, I_y$) por el Teorema de Steiner (Cuaderno Cinco, págs. 112–117)
El momento de inercia define la resistencia de la Tridilosa ante deflexiones (flechas), vibraciones y la distribución de rigideces en los nudos del pórtico ($I_{\text{Triditrabe}}$ vs. $I_{\text{Columna}}$):

1. **Homogeneización de la Sección Mixta:**
   Se transforma el área de los perfiles de acero ($A_{s,i}$) en un área equivalente de concreto ($A_{c,\text{eq},i}$) multiplicando por la relación modular $n$:
   $$n = \frac{E_s}{E_c}, \qquad A_{c,\text{eq},i} = n \cdot A_{s,i}$$
2. **Determinación del Eje Neutro / Centro de Gravedad ($y_{CG}$):**
   Sumando las capas de concreto (superior de espesor $t_{c,\text{sup}}$, e inferior de espesor $t_{c,\text{inf}}$ si existe) y los lechos de acero transformados:
   $$y_{CG} = \frac{\sum A_i y_i}{\sum A_i}$$
3. **Aplicación del Teorema de Jakob Steiner (Ejes Paralelos):**
   $$I_{\text{total}} = \sum \left( I_{0,i} + A_i d_i^2 \right)$$
   donde $I_{0,i} = \frac{b_i h_i^3}{12}$ es el momento de inercia propio de cada rectángulo respecto a su centroide local y $d_i = |y_i - y_{CG}|$ es la distancia al eje neutro compuesto.
   - **Comparativa de Eficiencia de Inercia (Cuaderno Cinco, págs. 115–117):**
     - Sección en **V** (concreto sólo arriba): $I \approx 150,862\text{ cm}^4$ (el eje neutro queda pegado a la losa superior).
     - Sección en **W** (con concreto inferior): $I \approx 1,742,644\text{ cm}^4$ (**$11.5\times$ mayor rigidez**).
     - Sección en **X** (con concreto inferior): $I \approx 2,207,971\text{ cm}^4$ (**$14.6\times$ mayor rigidez**).
     - Sección en **XX**: $I \approx 4,283,089\text{ cm}^4$ (**$28.4\times$ mayor rigidez**).

---

## 8. Teoría de Diseño III: Placas de Unión (Nodos), Soldadura y Descuento Real de Corte

### 8.1 Diseño Mecánico de las Placas de Unión en Nodos (Cuadernos Cinco y Seis)
1. **Regla de Espesor Mínimo:**
   El espesor de la placa de acero A-36 ($t_{\text{placa}}$) **nunca debe ser menor al espesor de ninguno de los elementos o diagonales que concurren a ella**:
   $$t_{\text{placa}} \ge \max_{i} (t_{\text{barra}, i})$$
2. **Revisión por Diferencia de Fuerzas Concurrentes ($\Delta F$) y Cortante ($V_r$):**
   - Si el cordón inferior es **corrido (continuo sin interrupciones)**, la placa sólo debe absorber la diferencia de fuerzas axiales entre un módulo y el adyacente ($\Delta F_k = |F_k - F_{k-1}|$, o expresado en área requerida $\Delta A_{S,k} = |A_{S,k} - A_{S,k-1}|$, Cuaderno Cinco, pág. 94) y la componente vertical de las diagonales.
   - Si el cordón se corta en el nodo, la placa debe diseñarse para transmitir el $100\%$ de la tensión máxima concurrente.
   - La **capacidad resistente al corte ($V_r$)** de la sección efectiva de la placa ($A_w = b_{\text{placa}} \cdot t_{\text{placa}}$) es (Cuaderno Seis, pág. 135):
     $$V_r = 0.60 \cdot F_y \cdot A_w$$
3. **Eliminación de Excentricidad en Nodos Intermedios (2 o más Lechos):**
   - En Tridilosas en `X` o de múltiples lechos, los ejes centroidales de las diagonales que llegan por arriba y por abajo a la placa intermedia **deben concurrir al mismo punto central** para no inducir momentos flexionantes parásitos ni doblar la placa (Cuaderno Cinco, pág. 93).

### 8.2 Geometría Exacta de la Traza en la Placa y Longitud Real de Corte de la Barra (Cuaderno Cinco, págs. 95–104)
Al fabricar la Tridilosa en taller, las barras diagonales no se cortan a la longitud teórica entre centros de nodos ($d$), porque la barra tiene un ancho/diámetro físico ($h_2$) y choca antes con la placa al estar inclinada. El Arq. Javier Castillo documenta el algoritmo trigonométrico exacto para obtener la **Traza de asiento** y la **Longitud Real de Corte ($L_{\text{barra}}$)**:

Dados:
- $h$: Peralte del módulo (o semimódulo en `X`) en $\text{cm}$.
- $\text{AM}_t$: Proyección horizontal de la diagonal en planta ($\text{AM}_t = \sqrt{(LM/2)^2 + (AM/2)^2}$, p. ej. $70.71\text{ cm}$ para un módulo de $100\times 100\text{ cm}$).
- $h_2$: Dimensión transversal crítica del perfil diagonal ($\text{diagonal exterior} = b\sqrt{2}$ si es PTR o Ángulo, o el **diámetro exterior** si es Tubo redondo).

**Algoritmo en 5 pasos:**
1. **Longitud teórica a ejes ($d$) y ángulo teórico con la vertical ($\alpha$):**
   $$d = \sqrt{\text{AM}_t^2 + h^2}, \qquad \alpha = \arctan\left(\frac{\text{AM}_t}{h}\right)$$
2. **Cateto adyacente efectivo ($d_2$) y ángulo de corrección por el ancho del perfil ($\beta$):**
   $$d_2 = \sqrt{d^2 - h_2^2}, \qquad \beta = \arctan\left(\frac{h_2}{d_2}\right)$$
3. **Ángulo corregido de la barra real ($\theta_{\text{real}}$) y Secante Real ($\text{sec}_{\text{real}}$):**
   $$\theta_{\text{real}} = \alpha - \beta, \qquad \text{sec}_{\text{real}} = \sec(\alpha - \beta) = \frac{1}{\cos(\alpha - \beta)}$$
4. **Traza horizontal sobre la placa de nudo ($\text{Traza}$):**
   $$\text{Traza} = h_2 \cdot \text{sec}_{\text{real}}$$
   *(El tamaño de la placa se define sumando las trazas de las diagonales más $1.5\times$ el diámetro del electrodo de soldadura para que los perfiles no se estorben al soldar).*
5. **Longitud Real de Corte de la Barra Diagonal ($L_{\text{barra}}$):**
   $$L_{\text{barra}} = h \cdot \text{sec}_{\text{real}}$$

### 8.3 Especificaciones de Soldadura Estructural (Cuaderno Seis, págs. 136–143)
* **Premisa fundamental:** *"La soldadura nunca debe ser causa de falla en la estructura"*.
* **Proceso:** Soldadura de arco eléctrico con electrodo recubierto (**SMAW** / AWS):
  - **Fondeo de alta penetración:** Electrodo celulósico **E-6010** (o E-6011).
  - **Relleno y acabado estructural:** Electrodo básico de bajo hidrógeno **E-7018** ($70,000\text{ lb/pulg}^2 \approx 4,920\text{ kg/cm}^2$ de resistencia mínima a la ruptura).
* **Aplicación en Diagonales:** Las diagonales deben soldarse a la placa de nudo **en todo su perímetro/contorno** (ya sean tubos, PTR o ángulos), utilizando juntas a tope en cuerdas continuas y juntas de filete en `T` o esquina en los conectores.

---

## 9. Estados Límite de Servicio (Flechas y Vibraciones) y Análisis Sísmico Estático

### 9.1 Control de Deflexiones Verticales (Flecha Permisible — NTC RCDF, Cuaderno Dos, pág. 30)
1. **En trabes y losas que NO soportan elementos no estructurales frágiles** (incluyendo efectos a largo plazo):
   $$\Delta_{\max} \le \frac{L}{240} + 0.5\text{ cm} \quad \left(\frac{L}{240} + 5\text{ mm}\right)$$
2. **En miembros cuyos desplazamientos afecten a muros de mampostería o elementos frágiles** (medido después de colocar los elementos no estructurales):
   $$\Delta_{\max} \le \frac{L}{480} + 0.3\text{ cm} \quad \left(\frac{L}{480} + 3\text{ mm}\right)$$
3. **En elementos en voladizo (cantiléver):** Los límites anteriores se duplican ($L/120 + 10\text{ mm}$ o $L/240 + 6\text{ mm}$).

### 9.2 Análisis Sísmico Estático y Ventaja de Masa de la Tridilosa (Cuaderno Once, págs. 256–261)
La fuerza sísmica horizontal $F_i$ en cada nivel $i$ de un edificio es directamente proporcional al peso $W_i$ (Carga Muerta + Carga Viva instantánea) de dicho entrepiso:

$$V_{\text{basal}} = \frac{c}{Q'} \sum_{i=1}^{N} W_i, \qquad F_i = V_{\text{basal}} \cdot \frac{W_i h_i}{\sum_{j=1}^{N} W_j h_j}$$

* **Impacto directo de la Tridilosa:**
  Como la Tridilosa elimina dos terceras partes del concreto muerto de los entrepisos, el peso total sísmico del edificio $\sum W_i$ se reduce drásticamente (en el edificio comparativo de 2 niveles con claros de $6\times 6\text{ m}$ del Cuaderno Once: **$W_{\text{total}} = 91.44\text{ ton}$ con Tridilosa** frente a **$145.51\text{ ton}$ con Losa Maciza** y **$131.11\text{ ton}$ con Losa Reticular**).
* En consecuencia, el **Cortante Basal Sísmico ($V_{\text{basal}}$)** en la Tridilosa se reduce en casi un **$40\%$** ($18.58\text{ ton}$ vs. $29.57\text{ ton}$), reduciendo proporcionalmente las secciones de columnas y el volumen de las zapatas de cimentación.

---

## 10. Cuantificación Paramétrica (BOM), Desperdicios y Criterios Constructivos

### 10.1 Fórmulas de Conteo Exacto de Elementos para Cuantificación (Cuaderno Diez y Puente Morelia)
Para un módulo de Tridilosa con $N_x$ módulos a lo largo y $N_y$ módulos a lo ancho:

| Elemento | Símbolo | Fórmula de Conteo en Tridilosa Tipo `V` (1 Lecho) | Fórmula de Conteo en Tridilosa Tipo `X` (2 Lechos) |
| :--- | :---: | :--- | :--- |
| **Diagonales Espaciales** | `d` | $4 \cdot N_x \cdot N_y$ | $8 \cdot N_x \cdot N_y$ |
| **Cordón Superior Longitudinal** | `cs` | $N_x \cdot (N_y + 1)$ | $N_x \cdot (N_y + 1)$ |
| **Cordón Superior Transversal** | `ts` | $(N_x + 1) \cdot N_y$ | $(N_x + 1) \cdot N_y$ |
| **Cordón Inferior Longitudinal** | `ci` | $(N_x - 1) \cdot N_y$ *(ó $N_x \cdot N_y$ con cierres)* | $N_x \cdot (N_y + 1)$ |
| **Cordón Inferior Transversal** | `ti` | $N_x \cdot (N_y - 1)$ *(ó $N_x \cdot N_y$ con cierres)* | $(N_x + 1) \cdot N_y$ |
| **Atiesadores Verticales** | `v` | $0$ *(opcional en bordes)* | $2 \cdot (N_x + 1)$ *(en bordes laterales)* |
| **Placas de Unión (Nodos)** | `pl` | $(N_x + 1)(N_y + 1) + N_x N_y$ | $2(N_x + 1)(N_y + 1) + N_x N_y$ |

### 10.2 Desperdicio y Eficiencia de Perfiles (Estructura Común vs. Aparente)
1. **Factor de Desperdicio Estándar en Taller:** Se considera un **$10\%$ adicional** sobre el peso neto teórico para cubrir cortes, despuntes y soldadura ($\text{Peso Bruto} = 1.10 \times \text{Peso Neto}$).
2. **Selección Económica de Perfiles (Cuaderno Diez, págs. 179–184):**
   - **Estructura Oculta / Común (Máxima Economía):** Utilizar **Ángulos de lados iguales** en diagonales y cordón superior, y **Varilla redonda / corrugada** en el cordón inferior a tensión. Esto reduce el consumo de acero en más de un **$27\%\text{ a }37\%$** (por ejemplo, de $27.51\text{ kg/m}^2$ a $19.96\text{ kg/m}^2$ en un tablero de $10\times 5\text{ m}$).
   - **Estructura Aparente / Arquitectónica:** Utilizar **PTR o Tubo Redondo** en diagonales y cuerdas cuando la estructura quedará a la vista por estética.
3. **Rendimiento de Fabricación (Mano de Obra):**
   - Una cuadrilla típica (1 Soldador de 1ª + 2 Ayudantes) en línea de producción habilita entre **$60\text{ y }125\text{ kg/jornada}$** según la densidad de la Tridilosa ($\sim 105\text{ kg/jornada}$ para estructuras ligeras de $\sim 17\text{ kg/m}^2$).
