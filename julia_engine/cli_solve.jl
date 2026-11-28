# ==============================================================================
# cli_solve.jl — Script ejecutable desde Rust para calcular cualquier Tridilosa
# Uso: julia cli_solve.jl <output.json> <tipo> <Lx> <Ly> <H> <Nx> <Ny> <apoyo> <CM> <CV> <familia> <auto_design>
# ==============================================================================

include("src/TridilosaCore.jl")
using .TridilosaCore

function main()
    out_file      = length(ARGS) >= 1  ? ARGS[1] : "tridilosa_result.json"
    topo_type     = length(ARGS) >= 2  ? ARGS[2] : "V"

    if topo_type == "CUSTOM_TSV" && length(ARGS) >= 3
        in_tsv = ARGS[3]
        report = load_and_analyze_custom_topology(in_tsv)
        export_report_to_json(report, out_file)
        println("OK | Nodos: $(length(report.topology.nodes)) | Barras: $(length(report.bar_results)) | Flecha max: $(round(report.max_deflection_mm, digits=2)) mm | Peso: $(round(report.net_steel_weight_kg, digits=2)) kg ($(round(report.steel_kg_m2, digits=2)) kg/m2)")
        return
    end

    span_x        = length(ARGS) >= 3  ? parse(Float64, ARGS[3]) : 10.0
    span_y        = length(ARGS) >= 4  ? parse(Float64, ARGS[4]) : 5.0
    depth_h       = length(ARGS) >= 5  ? parse(Float64, ARGS[5]) : 0.70
    modules_x     = length(ARGS) >= 6  ? parse(Int, ARGS[6])     : 10
    modules_y     = length(ARGS) >= 7  ? parse(Int, ARGS[7])     : 5
    support_mode  = length(ARGS) >= 8  ? ARGS[8]                 : "ENDS_X"
    dead_load     = length(ARGS) >= 9  ? parse(Float64, ARGS[9])  : 250.0
    live_load     = length(ARGS) >= 10 ? parse(Float64, ARGS[10]) : 250.0
    fam_str       = length(ARGS) >= 11 ? ARGS[11]                : "ANGLE"
    auto_des      = length(ARGS) >= 12 ? (lowercase(ARGS[12]) == "true") : true

    fam_sym = fam_str == "PTR" ? :PTR : (fam_str == "REBAR" ? :REBAR : :ANGLE)
    init_prof = fam_sym == :PTR ? "PTR 1\" Cal 14 (1V)" : "1\" x 1/8\""

    report = run_full_tridilosa_analysis(
        topology_type = topo_type,
        span_x = span_x,
        span_y = span_y,
        depth_h = depth_h,
        modules_x = modules_x,
        modules_y = modules_y,
        support_mode = support_mode,
        dead_load_kg_m2 = dead_load,
        live_load_kg_m2 = live_load,
        profile_family = fam_sym,
        initial_profile_name = init_prof,
        auto_design = auto_des
    )

    export_report_to_json(report, out_file)
    println("OK | Nodos: $(length(report.topology.nodes)) | Barras: $(length(report.bar_results)) | Flecha max: $(round(report.max_deflection_mm, digits=2)) mm | Peso: $(round(report.net_steel_weight_kg, digits=2)) kg ($(round(report.steel_kg_m2, digits=2)) kg/m2)")
end

main()
