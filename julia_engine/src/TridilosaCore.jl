# ==============================================================================
# TridilosaCore.jl — Punto de Entrada y Exportador JSON para la GUI en Rust
# ==============================================================================

module TridilosaCore

include("Catalogs.jl")
include("GeometryGenerator.jl")
include("MatrixSolver.jl")

using .Catalogs
using .GeometryGenerator
using .MatrixSolver

export run_full_tridilosa_analysis, analyze_existing_topology!, load_and_analyze_custom_topology, export_report_to_json

"""
    load_and_analyze_custom_topology(tsv_path::String) -> FullAnalysisReport

Lee una topología de nodos, barras y módulos dibujada o editada interactivamente
por el usuario desde un archivo TSV rápido y ejecuta el análisis matricial 3D + HCM + AISC.
"""
function load_and_analyze_custom_topology(tsv_path::String)::FullAnalysisReport
    t_start = time_ns()
    topology_type = "CUSTOM"
    depth_h = 0.70
    module_len_x = 1.0
    module_wid_y = 1.0
    dead_load_kg_m2 = 250.0
    live_load_kg_m2 = 250.0
    profile_family = :ANGLE
    auto_design = true

    nodes = Node3D[]
    bars  = Bar3D[]

    for line in eachline(tsv_path)
        s = strip(line)
        isempty(s) && continue
        parts = split(s, '\t')
        tag = parts[1]
        if tag == "META" && length(parts) >= 9
            topology_type   = String(parts[2])
            depth_h         = max(parse(Float64, parts[3]), 0.10)
            module_len_x    = max(parse(Float64, parts[4]), 0.10)
            module_wid_y    = max(parse(Float64, parts[5]), 0.10)
            dead_load_kg_m2 = parse(Float64, parts[6])
            live_load_kg_m2 = parse(Float64, parts[7])
            profile_family  = Symbol(parts[8])
            auto_design     = lowercase(parts[9]) == "true"
        elseif tag == "NODE" && length(parts) >= 8
            x = parse(Float64, parts[3])
            y = parse(Float64, parts[4])
            z = parse(Float64, parts[5])
            layer = String(parts[6])
            is_sup = lowercase(parts[7]) == "true"
            pz = parse(Float64, parts[8])
            idx = length(nodes) + 1
            gx = round(Int, x / max(module_len_x, 0.1))
            gy = round(Int, y / max(module_wid_y, 0.1))
            push!(nodes, Node3D(idx, x, y, z, layer, gx, gy, is_sup, is_sup, is_sup, 0.0, 0.0, pz, module_len_x * module_wid_y))
        elseif tag == "BAR" && length(parts) >= 9
            ni = parse(Int, parts[3])
            nj = parse(Int, parts[4])
            role = String(parts[5])
            mx = parse(Int, parts[6])
            my = parse(Int, parts[7])
            prof = String(parts[8])
            area = max(parse(Float64, parts[9]), 1.0)
            idx = length(bars) + 1
            L_m = 1.0
            if ni >= 1 && ni <= length(nodes) && nj >= 1 && nj <= length(nodes)
                p1 = nodes[ni]
                p2 = nodes[nj]
                L_m = max(sqrt((p2.x - p1.x)^2 + (p2.y - p1.y)^2 + (p2.z - p1.z)^2), 0.01)
            end
            push!(bars, Bar3D(idx, ni, nj, role, mx, my, L_m, prof, area, 2_039_000.0))
        end
    end

    if isempty(nodes)
        span_x = 10.0
        span_y = 5.0
    else
        xs = [n.x for n in nodes]
        ys = [n.y for n in nodes]
        zs = [n.z for n in nodes]
        span_x = max(maximum(xs) - minimum(xs), module_len_x)
        span_y = max(maximum(ys) - minimum(ys), module_wid_y)
        z_diff = maximum(zs) - minimum(zs)
        if z_diff > 0.05
            depth_h = z_diff
        end
    end

    modules_x = max(round(Int, span_x / max(module_len_x, 0.1)), 1)
    modules_y = max(round(Int, span_y / max(module_wid_y, 0.1)), 1)
    diag_len_m = sqrt((0.5 * module_len_x)^2 + (0.5 * module_wid_y)^2 + depth_h^2)
    secant_ratio = diag_len_m / max(depth_h, 0.1)

    topo = TridilosaTopology(
        topology_type, span_x, span_y, depth_h,
        modules_x, modules_y, 1,
        module_len_x, module_wid_y, diag_len_m, secant_ratio,
        nodes, bars
    )

    return analyze_existing_topology!(
        topo;
        dead_load_kg_m2 = dead_load_kg_m2,
        live_load_kg_m2 = live_load_kg_m2,
        profile_family = profile_family,
        auto_design = auto_design,
        t_start = t_start
    )
end

"""
    export_report_to_json(report::FullAnalysisReport, filepath::String)

Serializa el reporte completo de cálculo y diseño de Julia a un archivo JSON
ultraligero sin requerir dependencias externas, listo para ser leído por el
motor gráfico en Rust.
"""
function export_report_to_json(report::FullAnalysisReport, filepath::String)
    topo = report.topology
    open(filepath, "w") do io
        println(io, "{")
        println(io, "  \"status\": \"SUCCESS\",")
        println(io, "  \"solve_time_ms\": $(round(report.solve_time_ms, digits=3)),")
        println(io, "  \"topology_type\": \"$(topo.topology_type)\",")
        println(io, "  \"span_x\": $(topo.span_x),")
        println(io, "  \"span_y\": $(topo.span_y),")
        println(io, "  \"depth_h\": $(topo.depth_h),")
        println(io, "  \"modules_x\": $(topo.modules_x),")
        println(io, "  \"modules_y\": $(topo.modules_y),")
        println(io, "  \"num_layers\": $(topo.num_layers),")
        println(io, "  \"module_len_x\": $(round(topo.module_len_x, digits=4)),")
        println(io, "  \"module_wid_y\": $(round(topo.module_wid_y, digits=4)),")
        println(io, "  \"diag_len_m\": $(round(topo.diag_len_m, digits=4)),")
        println(io, "  \"secant_ratio\": $(round(topo.secant_ratio, digits=4)),")
        println(io, "  \"secant_ok\": $(topo.secant_ratio <= 1.5 ? "true" : "false"),")
        println(io, "  \"max_deflection_mm\": $(round(report.max_deflection_mm, digits=3)),")
        println(io, "  \"allowable_deflection_mm\": $(round(report.allowable_deflection_mm, digits=3)),")
        println(io, "  \"deflection_ok\": $(report.deflection_ok ? "true" : "false"),")
        println(io, "  \"composite_inertia_cm4\": $(round(report.composite_inertia_cm4, digits=2)),")
        println(io, "  \"net_steel_weight_kg\": $(round(report.net_steel_weight_kg, digits=2)),")
        println(io, "  \"gross_steel_weight_kg\": $(round(report.gross_steel_weight_kg, digits=2)),")
        println(io, "  \"steel_kg_m2\": $(round(report.steel_kg_m2, digits=2)),")
        println(io, "  \"concrete_volume_m3\": $(round(report.concrete_volume_m3, digits=3)),")
        println(io, "  \"num_plates\": $(report.num_plates),")
        println(io, "  \"plates_weight_kg\": $(round(report.plates_weight_kg, digits=2)),")

        # Nodos
        println(io, "  \"nodes\": [")
        for (i, n) in enumerate(topo.nodes)
            ux, uy, uz = report.displacements_cm[i]
            rx, ry, rz = report.reactions_kg[i]
            is_sup = (n.fix_x || n.fix_y || n.fix_z) ? "true" : "false"
            comma = i < length(topo.nodes) ? "," : ""
            println(io, "    {\"id\": $(n.id), \"x\": $(round(n.x, digits=4)), \"y\": $(round(n.y, digits=4)), \"z\": $(round(n.z, digits=4)), \"layer\": \"$(n.layer)\", \"is_support\": $is_sup, \"load_z_kg\": $(round(n.load_z_kg, digits=2)), \"ux_mm\": $(round(ux*10.0, digits=3)), \"uy_mm\": $(round(uy*10.0, digits=3)), \"uz_mm\": $(round(uz*10.0, digits=3)), \"rz_kg\": $(round(rz, digits=2))}$comma")
        end
        println(io, "  ],")

        # Barras
        println(io, "  \"bars\": [")
        for (i, b) in enumerate(report.bar_results)
            prof_escaped = replace(b.assigned_profile, "\"" => "\\\"")
            passes_str = b.passes ? "true" : "false"
            comma = i < length(report.bar_results) ? "," : ""
            println(io, "    {\"id\": $(b.bar_id), \"node_i\": $(b.node_i), \"node_j\": $(b.node_j), \"role\": \"$(b.role)\", \"module_x\": $(b.module_x), \"module_y\": $(b.module_y), \"length_cm\": $(round(b.length_cm, digits=2)), \"real_cut_cm\": $(round(b.real_cut_cm, digits=2)), \"plate_trace_cm\": $(round(b.plate_trace_cm, digits=2)), \"axial_fem_kg\": $(round(b.axial_force_fem_kg, digits=2)), \"axial_hcm_kg\": $(round(b.axial_force_hcm_kg, digits=2)), \"state\": \"$(b.state)\", \"profile\": \"$prof_escaped\", \"area_cm2\": $(round(b.area_cm2, digits=2)), \"weight_kg\": $(round(b.weight_kg, digits=3)), \"kl_r\": $(round(b.kl_r, digits=2)), \"capacity_kg\": $(round(b.capacity_kg, digits=2)), \"dc_ratio\": $(round(b.dc_ratio, digits=3)), \"passes\": $passes_str}$comma")
        end
        println(io, "  ]")
        println(io, "}")
    end
end

end # module TridilosaCore
