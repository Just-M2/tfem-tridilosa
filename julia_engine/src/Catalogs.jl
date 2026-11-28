# ==============================================================================
# Catalogs.jl — Catálogo de Perfiles Comerciales y Materiales para TRIDILOSA
# Basado en el Manual del Arq. Javier Castillo Juárez / Ing. Heberto Castillo
# ==============================================================================

module Catalogs

export ProfileSpec, get_catalog, compute_aisc_capacity, compute_real_cut_and_trace

"""
    ProfileSpec

Estructura que define un perfil de acero comercial para el armado de la Tridilosa.
- `name`: Nombre comercial (ej. `"2\" x 3/16\""`, `"PTR 1a"`, `"Varilla #4 (1/2\")"`)
- `family`: Familia (`:ANGLE`, `:PTR`, `:TUBE`, `:REBAR`)
- `area_cm2`: Área de la sección transversal bruta A (cm²)
- `weight_kg_m`: Peso lineal teórico (kg/m)
- `r_min_cm`: Radio de giro mínimo r_min (cm)
- `width_cm`: Ancho o diámetro nominal del perfil (cm)
- `diagonal_section_cm`: Dimensión de sección diagonal o diámetro (h2 en cm) para cálculo de traza en placa
- `thickness_mm`: Espesor de pared del perfil (mm) para validar espesor mínimo de placa de nodo
- `fy_kg_cm2`: Esfuerzo de fluencia mínimo Fy (kg/cm²)
"""
struct ProfileSpec
    name::String
    family::Symbol
    area_cm2::Float64
    weight_kg_m::Float64
    r_min_cm::Float64
    width_cm::Float64
    diagonal_section_cm::Float64
    thickness_mm::Float64
    fy_kg_cm2::Float64
end

const E_STEEL_KG_CM2 = 2_039_000.0 # Módulo de elasticidad del acero (kg/cm²)

"""
    get_catalog(family::Symbol = :ALL) -> Vector{ProfileSpec}

Devuelve el catálogo de perfiles comerciales validado contra las tablas de
capacidades de los Cuadernos Cinco, Nueve y Diez del Manual de Tridilosa.
"""
function get_catalog(family::Symbol = :ALL)::Vector{ProfileSpec}
    profiles = ProfileSpec[
        # ----------------------------------------------------------------------
        # 1. ÁNGULOS DE LADOS IGUALES (LI - ASTM A36, Fy = 2530 kg/cm²)
        # Exactamente calibrados con las Tablas del Cuaderno 5 (págs. 71, 85, 87)
        # ----------------------------------------------------------------------
        ProfileSpec("3/4\" x 1/8\"",   :ANGLE,  1.11, 0.868, 0.38, 1.905, 1.905 * sqrt(2), 3.175, 2530.0),
        ProfileSpec("1\" x 1/8\"",     :ANGLE,  1.52, 1.189, 0.51, 2.540, 2.540 * sqrt(2), 3.175, 2530.0),
        ProfileSpec("1\" x 3/16\"",    :ANGLE,  2.21, 1.735, 0.48, 2.540, 2.540 * sqrt(2), 4.763, 2530.0),
        ProfileSpec("1 1/2\" x 1/8\"", :ANGLE,  2.34, 1.835, 0.76, 3.810, 3.810 * sqrt(2), 3.175, 2530.0),
        ProfileSpec("2\" x 1/8\"",     :ANGLE,  3.10, 2.436, 1.02, 5.080, 5.080 * sqrt(2), 3.175, 2530.0),
        ProfileSpec("2\" x 3/16\"",    :ANGLE,  4.61, 3.617, 1.02, 5.080, 5.080 * sqrt(2), 4.763, 2530.0),
        ProfileSpec("2 1/2\" x 3/16\"",:ANGLE,  5.81, 4.565, 1.24, 6.350, 6.350 * sqrt(2), 4.763, 2530.0),
        ProfileSpec("2 1/2\" x 1/4\"", :ANGLE,  7.68, 6.036, 1.24, 6.350, 6.350 * sqrt(2), 6.350, 2530.0),
        ProfileSpec("3\" x 1/4\"",     :ANGLE,  9.29, 7.296, 1.59, 7.620, 7.620 * sqrt(2), 6.350, 2530.0),
        ProfileSpec("3\" x 5/16\"",    :ANGLE, 11.48, 9.017, 1.50, 7.620, 7.620 * sqrt(2), 7.938, 2530.0),
        ProfileSpec("4\" x 1/4\"",     :ANGLE, 12.52, 9.835, 2.01,10.160,10.160 * sqrt(2), 6.350, 2530.0),
        ProfileSpec("4\" x 3/8\"",     :ANGLE, 18.45,14.480, 1.98,10.160,10.160 * sqrt(2), 9.525, 2530.0),

        # ----------------------------------------------------------------------
        # 2. PERFILES TUBULARES ESTRUCTURALES (PTR Cuadrados - Cuadernos 9 y 10)
        # ----------------------------------------------------------------------
        ProfileSpec("PTR 1\" Cal 14 (1V)",   :PTR,  2.07, 1.620, 0.95, 2.540, 2.540 * sqrt(2), 1.89, 2530.0),
        ProfileSpec("PTR 1\" Cal 11 (1B)",   :PTR,  2.68, 2.100, 0.91, 2.540, 2.540 * sqrt(2), 3.00, 2530.0),
        ProfileSpec("PTR 1.5\" Cal 14 (1.5V)",:PTR, 3.16, 2.480, 1.46, 3.810, 3.810 * sqrt(2), 1.89, 2530.0),
        ProfileSpec("PTR 1.5\" Cal 11 (1.5B)",:PTR, 3.76, 2.950, 1.42, 3.810, 3.810 * sqrt(2), 3.00, 2530.0),
        ProfileSpec("PTR 2\" Cal 11 (2B)",   :PTR,  5.10, 4.000, 1.93, 5.080, 5.080 * sqrt(2), 3.00, 2530.0),
        ProfileSpec("PTR 2\" Cal 9 (2R)",    :PTR,  6.25, 4.900, 1.89, 5.080, 5.080 * sqrt(2), 3.80, 2530.0),
        ProfileSpec("PTR 2.5\" Cal 11 (2.5V)",:PTR, 6.50, 5.100, 2.44, 6.350, 6.350 * sqrt(2), 3.00, 2530.0),
        ProfileSpec("PTR 2.5\" Cal 7 (2.5A)",:PTR,  8.24, 6.470, 2.38, 6.350, 6.350 * sqrt(2), 4.50, 2530.0),
        ProfileSpec("PTR 3\" Cal 7 (3A)",    :PTR, 10.15, 7.970, 2.90, 7.620, 7.620 * sqrt(2), 4.50, 2530.0),
        ProfileSpec("PTR 4\" Cal 7 (4A)",    :PTR, 13.80,10.830, 3.92,10.160,10.160 * sqrt(2), 4.50, 2530.0),

        # ----------------------------------------------------------------------
        # 3. VARILLAS CORRUGADAS / REDONDOS (AR-42, Fy = 4200 o A-36, Fy = 2530)
        # ----------------------------------------------------------------------
        ProfileSpec("Varilla #3 (3/8\")",    :REBAR, 0.71, 0.557, 0.24, 0.953, 0.953, 9.53, 4200.0),
        ProfileSpec("Varilla #4 (1/2\")",    :REBAR, 1.27, 0.996, 0.32, 1.270, 1.270,12.70, 4200.0),
        ProfileSpec("Varilla #5 (5/8\")",    :REBAR, 1.98, 1.552, 0.40, 1.588, 1.588,15.88, 4200.0),
        ProfileSpec("Varilla #6 (3/4\")",    :REBAR, 2.85, 2.235, 0.48, 1.905, 1.905,19.05, 4200.0),
        ProfileSpec("Varilla #8 (1\")",      :REBAR, 5.07, 3.975, 0.64, 2.540, 2.540,25.40, 4200.0),
        ProfileSpec("Varilla #10 (1 1/4\")", :REBAR, 7.92, 6.225, 0.79, 3.175, 3.175,31.75, 4200.0),
        ProfileSpec("Varilla #12 (1 1/2\")", :REBAR,11.40, 8.938, 0.95, 3.810, 3.810,38.10, 4200.0)
    ]

    if family == :ALL
        return profiles
    else
        return filter(p -> p.family == family, profiles)
    end
end

"""
    compute_aisc_capacity(prof::ProfileSpec, length_cm::Float64; k_factor::Float64 = 1.0)

Calcula la relación de esbeltez `kl_r`, la capacidad admisible a compresión `cap_comp_kg`
y la capacidad admisible a tensión `cap_tens_kg` en kg, siguiendo exactamente las ecuaciones
del AISC ASD y RCDF-2004 empleadas en el Cuaderno Cinco (págs. 65-71).
"""
function compute_aisc_capacity(prof::ProfileSpec, length_cm::Float64; k_factor::Float64 = 1.0)
    kl = k_factor * length_cm
    kl_r = kl / prof.r_min_cm

    # Relación de esbeltez límite Cc (Euler / AISC)
    Cc = sqrt(2.0 * pi^2 * E_STEEL_KG_CM2 / prof.fy_kg_cm2)

    # 1. Capacidad a Compresión (RCDF limita KL/r <= 200)
    cap_comp_kg = 0.0
    if kl_r <= 200.0 && prof.family != :REBAR
        if kl_r < Cc
            # Columna intermedia / corta (Pandeo Inelástico AISC)
            num = (1.0 - (kl_r^2) / (2.0 * Cc^2)) * prof.fy_kg_cm2
            den = (5.0 / 3.0) + (3.0 * kl_r) / (8.0 * Cc) - (kl_r^3) / (8.0 * Cc^3)
            Fa = num / den
        else
            # Columna esbelta (Pandeo Elástico de Euler AISC)
            Fa = (12.0 * pi^2 * E_STEEL_KG_CM2) / (23.0 * (kl_r^2))
        end
        cap_comp_kg = Fa * prof.area_cm2
    end

    # 2. Capacidad a Tensión (Ft = 0.60 * Fy; KL/r <= 240 excepto en varillas que no tienen límite)
    cap_tens_kg = 0.0
    if prof.family == :REBAR || kl_r <= 240.0
        Ft = 0.60 * prof.fy_kg_cm2
        cap_tens_kg = Ft * prof.area_cm2
    end

    return (kl_r = kl_r, cap_comp_kg = cap_comp_kg, cap_tens_kg = cap_tens_kg, Cc = Cc)
end

"""
    compute_real_cut_and_trace(h_peralte_cm::Float64, am_proj_cm::Float64, h2_diag_section_cm::Float64)

Calcula la longitud teórica de la barra, el ángulo corregido por el espesor/diagonal del perfil,
la traza horizontal sobre la placa de nudo (cm) y la longitud real de corte de la barra (cm),
según las fórmulas del Cuaderno Cinco (págs. 96–104).
"""
function compute_real_cut_and_trace(h_peralte_cm::Float64, am_proj_cm::Float64, h2_diag_section_cm::Float64)
    d_theo = sqrt(h_peralte_cm^2 + am_proj_cm^2)
    alpha_deg = atand(am_proj_cm / h_peralte_cm)

    # Descuento por el ancho/diagonal del perfil h2
    d2 = sqrt(max(d_theo^2 - h2_diag_section_cm^2, 1e-6))
    beta_deg = atand(h2_diag_section_cm / d2)

    real_angle_deg = max(alpha_deg - beta_deg, 0.0)
    sec_real = secd(real_angle_deg)

    trace_cm = h2_diag_section_cm * sec_real
    real_bar_length_cm = h_peralte_cm * sec_real

    return (
        d_theoretical_cm = d_theo,
        alpha_deg = alpha_deg,
        beta_deg = beta_deg,
        sec_real = sec_real,
        trace_cm = trace_cm,
        real_cut_length_cm = real_bar_length_cm
    )
end

end # module Catalogs
