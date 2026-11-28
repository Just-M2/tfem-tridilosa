# ==============================================================================
# MatrixSolver.jl — Solver por Método Matricial de la Rigidez 3D + Método HCM
# ==============================================================================

module MatrixSolver

using LinearAlgebra
using SparseArrays
using ..Catalogs
using ..GeometryGenerator

export BarAnalysisResult, FullAnalysisReport, run_full_tridilosa_analysis, analyze_existing_topology!

struct BarAnalysisResult
    bar_id::Int
    node_i::Int
    node_j::Int
    role::String
    module_x::Int
    module_y::Int
    length_cm::Float64
    real_cut_cm::Float64
    plate_trace_cm::Float64
    axial_force_fem_kg::Float64  # Positivo = Tensión, Negativo = Compresión
    axial_force_hcm_kg::Float64  # Fuerza estimada por Método Simplificado Heberto Castillo
    state::String                # "TENSION", "COMPRESSION", "ZERO"
    assigned_profile::String
    area_cm2::Float64
    weight_kg::Float64
    kl_r::Float64
    capacity_kg::Float64
    dc_ratio::Float64
    passes::Bool
end

struct FullAnalysisReport
    topology::TridilosaTopology
    displacements_cm::Vector{NTuple{3, Float64}}
    reactions_kg::Vector{NTuple{3, Float64}}
    bar_results::Vector{BarAnalysisResult}
    max_deflection_mm::Float64
    allowable_deflection_mm::Float64
    deflection_ok::Bool
    composite_inertia_cm4::Float64
    net_steel_weight_kg::Float64
    gross_steel_weight_kg::Float64
    steel_kg_m2::Float64
    concrete_volume_m3::Float64
    num_plates::Int
    plates_weight_kg::Float64
    solve_time_ms::Float64
end

"""
    solve_stiffness_matrix_3d(topo::TridilosaTopology)

Ensambla la matriz de rigidez global 3D dispersa `[K]` (en kg y cm) y resuelve `{D} = [K] \\ {P}`.
Incluye regularización elástica mínima en grados de libertad coplanares para evitar
singularidades numéricas en nudos planos.
"""
function solve_stiffness_matrix_3d(topo::TridilosaTopology)
    nnodes = length(topo.nodes)
    nbars  = length(topo.bars)
    ndof   = 3 * nnodes

    if nnodes == 0 || nbars == 0
        return zeros(Float64, ndof), zeros(Float64, ndof), zeros(Float64, nbars)
    end

    I_idx = Int[]
    J_idx = Int[]
    V_val = Float64[]

    for bar in topo.bars
        if bar.node_i < 1 || bar.node_i > nnodes || bar.node_j < 1 || bar.node_j > nnodes
            continue
        end
        ni = topo.nodes[bar.node_i]
        nj = topo.nodes[bar.node_j]

        # Coordenadas en cm para consistencia con E (kg/cm²) y A (cm²)
        dx = (nj.x - ni.x) * 100.0
        dy = (nj.y - ni.y) * 100.0
        dz = (nj.z - ni.z) * 100.0
        L_cm = max(sqrt(dx^2 + dy^2 + dz^2), 1.0)

        cx = dx / L_cm
        cy = dy / L_cm
        cz = dz / L_cm

        k_axial = (bar.E_kg_cm2 * bar.area_cm2) / L_cm
        c = [cx, cy, cz]
        G = k_axial * (c * c')
        ke = [G  -G;
             -G   G]

        dofs = [
            3 * ni.id - 2, 3 * ni.id - 1, 3 * ni.id,
            3 * nj.id - 2, 3 * nj.id - 1, 3 * nj.id
        ]

        for a in 1:6, b in 1:6
            push!(I_idx, dofs[a])
            push!(J_idx, dofs[b])
            push!(V_val, ke[a, b])
        end
    end

    # Pequeña rigidez de estabilización numérica en la diagonal (1e-2 kg/cm)
    for d in 1:ndof
        push!(I_idx, d)
        push!(J_idx, d)
        push!(V_val, 1e-2)
    end

    K = sparse(I_idx, J_idx, V_val, ndof, ndof)

    # Vector de cargas nodales P (en kg) y grados de libertad libres
    P = zeros(Float64, ndof)
    is_free = trues(ndof)

    for n in topo.nodes
        P[3 * n.id - 2] = n.load_x_kg
        P[3 * n.id - 1] = n.load_y_kg
        P[3 * n.id]     = n.load_z_kg

        if n.fix_x; is_free[3 * n.id - 2] = false; end
        if n.fix_y; is_free[3 * n.id - 1] = false; end
        if n.fix_z; is_free[3 * n.id]     = false; end
    end

    free_dofs = findall(is_free)
    D = zeros(Float64, ndof)

    # Resolver sólo si existe al menos un apoyo restringido
    if !isempty(free_dofs) && length(free_dofs) < ndof
        K_ff = K[free_dofs, free_dofs]
        P_f  = P[free_dofs]
        D[free_dofs] = K_ff \ P_f
        # Acotar desplazamientos espurios en nodos aún desconectados durante el dibujo libre
        for i in eachindex(D)
            if !isfinite(D[i]) || abs(D[i]) > 500.0
                D[i] = clamp(isfinite(D[i]) ? D[i] : 0.0, -50.0, 50.0)
            end
        end
    end

    R = K * D - P

    # Calcular fuerzas axiales internas en cada barra (kg)
    axial_forces = zeros(Float64, nbars)
    for (idx, bar) in enumerate(topo.bars)
        if bar.node_i < 1 || bar.node_i > nnodes || bar.node_j < 1 || bar.node_j > nnodes
            continue
        end
        ni = topo.nodes[bar.node_i]
        nj = topo.nodes[bar.node_j]

        dx = (nj.x - ni.x) * 100.0
        dy = (nj.y - ni.y) * 100.0
        dz = (nj.z - ni.z) * 100.0
        L_cm = max(sqrt(dx^2 + dy^2 + dz^2), 1.0)
        cx, cy, cz = dx / L_cm, dy / L_cm, dz / L_cm

        ui = [D[3 * ni.id - 2], D[3 * ni.id - 1], D[3 * ni.id]]
        uj = [D[3 * nj.id - 2], D[3 * nj.id - 1], D[3 * nj.id]]

        du_local = cx * (uj[1] - ui[1]) + cy * (uj[2] - ui[2]) + cz * (uj[3] - ui[3])
        axial_forces[idx] = (bar.E_kg_cm2 * bar.area_cm2 / L_cm) * du_local
    end

    return D, R, axial_forces
end

"""
    compute_hcm_simplified_forces(topo::TridilosaTopology, total_load_kg_m2::Float64)

Calcula los esfuerzos axiales por pieza usando el Método Simplificado del Ing. Heberto Castillo
(Cuadernos Cinco y Nueve):
- Cortante V(x) = w*L/2 - w*x -> dividido entre el número de diagonales y multiplicado por la secante (L_d / H).
- Momento M(x) = (w*x/2)*(L - x) -> dividido entre el peralte H y entre el número de ramas.
"""
function compute_hcm_simplified_forces(topo::TridilosaTopology, total_load_kg_m2::Float64)::Vector{Float64}
    L = topo.span_x
    B = topo.span_y
    H = topo.depth_h
    w_lineal = total_load_kg_m2 * B # Carga lineal total (kg/m)

    n_diag_per_section = 2 * topo.modules_y
    n_bot_branches = topo.topology_type == "X" ? (topo.modules_y + 1) : topo.modules_y
    n_top_modules  = topo.modules_y

    hcm_forces = zeros(Float64, length(topo.bars))

    for (idx, bar) in enumerate(topo.bars)
        ni = topo.nodes[bar.node_i]
        nj = topo.nodes[bar.node_j]
        xm = 0.5 * (ni.x + nj.x)

        # Cortante y momento en la coordenada del módulo
        Vx = w_lineal * (0.5 * L - xm)
        Mx = 0.5 * w_lineal * xm * (L - xm)

        if bar.role == "d"
            # Esfuerzo en diagonal = (Vx / n_diag) * secante
            vp_mag = (abs(Vx) / n_diag_per_section) * topo.secant_ratio
            # Determinar signo (tensión o compresión según pendiente hacia el apoyo más cercano)
            top_n = ni.z > nj.z ? ni : nj
            bot_n = ni.z > nj.z ? nj : ni
            # En una viga simplemente apoyada, las diagonales que bajan hacia el centro trabajan a tensión
            towards_center = (xm <= 0.5 * L) ? (bot_n.x > top_n.x) : (bot_n.x < top_n.x)
            hcm_forces[idx] = towards_center ? vp_mag : -vp_mag

        elseif bar.role == "ci"
            # Cordón inferior a tensión: F = Mx / (H * n_ramas)
            hcm_forces[idx] = (Mx / H) / max(n_bot_branches, 1)

        elseif bar.role == "cs"
            # Cordón superior a compresión: ramas centrales toman el doble que las laterales (Cuaderno 9, pág. 177)
            is_lateral = (ni.grid_j == 0 || ni.grid_j == topo.modules_y)
            if is_lateral
                hcm_forces[idx] = -((Mx / H) / (2.0 * max(n_top_modules, 1)))
            else
                hcm_forces[idx] = -((Mx / H) / max(n_top_modules, 1))
            end
        else
            # Transversales y verticales toman esfuerzos secundarios
            hcm_forces[idx] = 0.0
        end
    end

    return hcm_forces
end

"""
    compute_composite_inertia_steiner(topo::TridilosaTopology, slab_thickness_cm::Float64, fc_kg_cm2::Float64)

Calcula el momento de inercia compuesto Ix (cm⁴) de la sección transversal de la Tridilosa
aplicando homogeneización acero-concreto y el Teorema de Steiner (Cuaderno Cinco, págs. 112–117).
"""
function compute_composite_inertia_steiner(topo::TridilosaTopology, slab_thickness_cm::Float64, fc_kg_cm2::Float64)::Float64
    b_cm = topo.span_y * 100.0
    h_total_cm = topo.depth_h * 100.0
    tc = max(slab_thickness_cm, 5.0)

    Ec = 14_000.0 * sqrt(max(fc_kg_cm2, 200.0))
    n_modular = 2_039_000.0 / Ec

    # Área y centroide de la capa de concreto superior (referido a z = 0 en el lecho inferior)
    A_conc = b_cm * tc
    y_conc = h_total_cm + 0.5 * tc
    I0_conc = (b_cm * tc^3) / 12.0

    # Área equivalente de las ramas de acero inferiores (z = 0) y superiores (z = h_total_cm)
    n_bot = topo.topology_type == "X" ? (topo.modules_y + 1) : topo.modules_y
    n_top = topo.modules_y + 1

    # Tomar área promedio de cuerdas inferiores y superiores
    area_ci = 4.61
    area_cs = 2.34
    for b in topo.bars
        if b.role == "ci"; area_ci = max(area_ci, b.area_cm2); end
        if b.role == "cs"; area_cs = max(area_cs, b.area_cm2); end
    end

    A_steel_bot_eq = n_modular * (n_bot * area_ci)
    y_bot = 0.0

    A_steel_top_eq = n_modular * (n_top * area_cs)
    y_top = h_total_cm

    A_total = A_conc + A_steel_bot_eq + A_steel_top_eq
    y_cg = (A_conc * y_conc + A_steel_bot_eq * y_bot + A_steel_top_eq * y_top) / A_total

    # Teorema de Steiner: I = sum(I_0 + A * d^2)
    I_steiner = (I0_conc + A_conc * (y_conc - y_cg)^2) +
                (A_steel_bot_eq * (y_bot - y_cg)^2) +
                (A_steel_top_eq * (y_top - y_cg)^2)

    return I_steiner
end

"""
    analyze_existing_topology!(topo::TridilosaTopology; kwargs...) -> FullAnalysisReport

Ejecuta el cálculo matricial 3D, el método simplificado HCM, el diseño AISC/RCDF y la
cuantificación sobre una topología existente (paramétrica o dibujada libremente por el usuario).
"""
function analyze_existing_topology!(
    topo::TridilosaTopology;
    dead_load_kg_m2::Float64 = 250.0,
    live_load_kg_m2::Float64 = 250.0,
    slab_thickness_cm::Float64 = 5.0,
    fc_kg_cm2::Float64 = 250.0,
    profile_family::Symbol = :ANGLE,
    initial_profile_name::String = "1\" x 1/8\"",
    auto_design::Bool = true,
    use_concrete_top_compression::Bool = true,
    waste_pct::Float64 = 10.0,
    t_start::UInt64 = time_ns()
)::FullAnalysisReport

    catalog = get_catalog(profile_family)
    init_prof = catalog[1]
    for p in catalog
        if p.name == initial_profile_name
            init_prof = p
            break
        end
    end

    total_load_kg_m2 = dead_load_kg_m2 + live_load_kg_m2

    # 1ra Pasada del Solver Matricial 3D
    D, R, fem_forces = solve_stiffness_matrix_3d(topo)
    hcm_forces = compute_hcm_simplified_forces(topo, total_load_kg_m2)

    # Si auto_design está activo, seleccionamos el perfil óptimo del catálogo para cada barra y re-resolvemos
    if auto_design && !isempty(topo.bars)
        for (idx, bar) in enumerate(topo.bars)
            L_cm = max(bar.length_m * 100.0, 1.0)
            force_kg = fem_forces[idx]

            # Si hay losa de concreto superior y el cordón superior está en compresión,
            # sólo requiere resistir carga de colado/montaje (~30% de la fuerza total) y pandeo (Cuaderno 5, pág. 82)
            design_force_kg = force_kg
            if use_concrete_top_compression && (bar.role == "cs" || bar.role == "ts") && force_kg < 0.0
                design_force_kg = 0.25 * force_kg
            end

            chosen = catalog[end]
            for prof in catalog
                cap = compute_aisc_capacity(prof, L_cm)
                if design_force_kg < -1e-2 # Compresión
                    if cap.cap_comp_kg >= abs(design_force_kg) && cap.kl_r <= 200.0
                        chosen = prof
                        break
                    end
                else # Tensión o barra secundaria
                    if cap.cap_tens_kg >= abs(design_force_kg) && cap.kl_r <= 200.0
                        chosen = prof
                        break
                    end
                end
            end

            bar.assigned_profile = chosen.name
            bar.area_cm2 = chosen.area_cm2
        end

        # 2da Pasada del Solver Matricial 3D con las rigideces reales de los perfiles diseñados
        D, R, fem_forces = solve_stiffness_matrix_3d(topo)
    end

    # Construir resultados detallados por barra (incluyendo longitud real de corte y traza en placa)
    bar_results = Vector{BarAnalysisResult}(undef, length(topo.bars))
    net_steel_weight_kg = 0.0

    # Proyección horizontal para cálculo de traza de diagonales
    am_proj_cm = max(sqrt((0.5 * topo.module_len_x * 100.0)^2 + (0.5 * topo.module_wid_y * 100.0)^2), 10.0)
    h_layer_cm = max((topo.depth_h / max(topo.num_layers, 1)) * 100.0, 10.0)

    for (idx, bar) in enumerate(topo.bars)
        prof = init_prof
        for p in catalog
            if p.name == bar.assigned_profile
                prof = p
                break
            end
        end

        L_cm = max(bar.length_m * 100.0, 1.0)
        cap = compute_aisc_capacity(prof, L_cm)
        f_fem = fem_forces[idx]
        f_hcm = hcm_forces[idx]

        # Evaluar demanda vs capacidad
        eff_force = f_fem
        if use_concrete_top_compression && (bar.role == "cs" || bar.role == "ts") && f_fem < 0.0
            eff_force = 0.25 * f_fem
        end

        if f_fem < -1.0
            state = "COMPRESSION"
            avail_cap = cap.cap_comp_kg
            dc = avail_cap > 0.0 ? abs(eff_force) / avail_cap : 99.9
            passes = (avail_cap > 0.0) && (dc <= 1.0) && (cap.kl_r <= 200.0)
        elseif f_fem > 1.0
            state = "TENSION"
            avail_cap = cap.cap_tens_kg
            dc = avail_cap > 0.0 ? abs(eff_force) / avail_cap : 99.9
            passes = (avail_cap > 0.0) && (dc <= 1.0)
        else
            state = "ZERO"
            avail_cap = max(cap.cap_comp_kg, cap.cap_tens_kg)
            dc = 0.01
            passes = cap.kl_r <= 200.0
        end

        # Longitud real de corte y traza sobre la placa (Cuaderno 5, págs. 96-104)
        if bar.role == "d"
            cut_info = compute_real_cut_and_trace(h_layer_cm, am_proj_cm, prof.diagonal_section_cm)
            real_cut_cm = cut_info.real_cut_length_cm
            trace_cm = cut_info.trace_cm
        else
            real_cut_cm = max(L_cm - prof.width_cm, 0.90 * L_cm)
            trace_cm = prof.width_cm
        end

        w_bar = prof.weight_kg_m * bar.length_m
        net_steel_weight_kg += w_bar

        bar_results[idx] = BarAnalysisResult(
            bar.id, bar.node_i, bar.node_j, bar.role, bar.module_x, bar.module_y,
            L_cm, real_cut_cm, trace_cm, f_fem, f_hcm, state,
            prof.name, prof.area_cm2, w_bar, cap.kl_r, avail_cap, dc, passes
        )
    end

    # Cuantificación de placas de unión
    num_plates = length(topo.nodes)
    plates_weight_kg = num_plates * 0.3735
    total_net_kg = net_steel_weight_kg + plates_weight_kg
    total_gross_kg = total_net_kg * (1.0 + waste_pct / 100.0)
    area_m2 = max(topo.span_x * topo.span_y, 1.0)
    steel_kg_m2 = total_net_kg / area_m2
    concrete_vol_m3 = area_m2 * (slab_thickness_cm / 100.0)

    # Desplazamientos y flecha máxima vertical (mm)
    disps = Vector{NTuple{3, Float64}}(undef, length(topo.nodes))
    reacts = Vector{NTuple{3, Float64}}(undef, length(topo.nodes))
    max_defl_cm = 0.0
    for (idx, n) in enumerate(topo.nodes)
        ux, uy, uz = D[3 * idx - 2], D[3 * idx - 1], D[3 * idx]
        rx, ry, rz = R[3 * idx - 2], R[3 * idx - 1], R[3 * idx]
        disps[idx] = (ux, uy, uz)
        reacts[idx] = (rx, ry, rz)
        if abs(uz) > max_defl_cm
            max_defl_cm = abs(uz)
        end
    end

    max_deflection_mm = max_defl_cm * 10.0
    allowable_deflection_mm = (min(max(topo.span_x, 1.0), max(topo.span_y, 1.0)) * 1000.0) / 240.0 + 5.0
    deflection_ok = max_deflection_mm <= allowable_deflection_mm

    composite_I = compute_composite_inertia_steiner(topo, slab_thickness_cm, fc_kg_cm2)
    solve_time_ms = (time_ns() - t_start) / 1e6

    return FullAnalysisReport(
        topo, disps, reacts, bar_results,
        max_deflection_mm, allowable_deflection_mm, deflection_ok,
        composite_I, total_net_kg, total_gross_kg, steel_kg_m2,
        concrete_vol_m3, num_plates, plates_weight_kg, solve_time_ms
    )
end

"""
    run_full_tridilosa_analysis(; kwargs...) -> FullAnalysisReport

Ejecuta el ciclo completo de generación, cálculo matricial 3D (con re-análisis tras
auto-diseño si `auto_design = true`), método simplificado HCM, diseño AISC/RCDF y cuantificación.
"""
function run_full_tridilosa_analysis(;
    topology_type::String = "V",
    span_x::Float64 = 10.0,
    span_y::Float64 = 5.0,
    depth_h::Float64 = 0.70,
    modules_x::Int = 10,
    modules_y::Int = 5,
    support_mode::String = "ENDS_X",
    cantilever_modules::Int = 2,
    dead_load_kg_m2::Float64 = 250.0,
    live_load_kg_m2::Float64 = 250.0,
    slab_thickness_cm::Float64 = 5.0,
    fc_kg_cm2::Float64 = 250.0,
    profile_family::Symbol = :ANGLE,
    initial_profile_name::String = "1\" x 1/8\"",
    auto_design::Bool = true,
    use_concrete_top_compression::Bool = true,
    waste_pct::Float64 = 10.0
)::FullAnalysisReport

    t_start = time_ns()
    catalog = get_catalog(profile_family)
    init_prof = catalog[1]
    for p in catalog
        if p.name == initial_profile_name
            init_prof = p
            break
        end
    end

    total_load_kg_m2 = dead_load_kg_m2 + live_load_kg_m2

    topo = generate_tridilosa_topology(
        topology_type = topology_type,
        span_x = span_x,
        span_y = span_y,
        depth_h = depth_h,
        modules_x = modules_x,
        modules_y = modules_y,
        support_mode = support_mode,
        cantilever_modules = cantilever_modules,
        total_load_kg_m2 = total_load_kg_m2,
        default_profile = init_prof.name,
        default_area_cm2 = init_prof.area_cm2
    )

    return analyze_existing_topology!(
        topo;
        dead_load_kg_m2 = dead_load_kg_m2,
        live_load_kg_m2 = live_load_kg_m2,
        slab_thickness_cm = slab_thickness_cm,
        fc_kg_cm2 = fc_kg_cm2,
        profile_family = profile_family,
        initial_profile_name = initial_profile_name,
        auto_design = auto_design,
        use_concrete_top_compression = use_concrete_top_compression,
        waste_pct = waste_pct,
        t_start = t_start
    )
end

end # module MatrixSolver
