let safeDiv a b =
    match b with
    | 0 -> None
    | _ -> Some (a / b)

let show r =
    match r with
    | Some v -> printfn "ok %d" v
    | None -> printfn "div by zero"

[<EntryPoint>]
let main argv =
    show (safeDiv 10 2)
    show (safeDiv 7 0)
    let r = safeDiv 9 3
    match r with
    | Some v when v > 2 -> printfn "big %d" v
    | Some v -> printfn "small %d" v
    | None -> printfn "none"
    0
