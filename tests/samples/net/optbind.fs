let half n =
    match n % 2 with
    | 0 -> Some (n / 2)
    | _ -> None

[<EntryPoint>]
let main argv =
    let a = Option.bind (fun v -> half v) (half 12)
    let b = half 6 |> Option.bind (fun v -> half v)
    Option.iter (fun v -> printfn "a=%d" v) a
    Option.iter (fun v -> printfn "b=%d" v) b
    printfn "b none=%b" (b = None)
    half 40 |> Option.bind (fun v -> half v) |> Option.iter (fun v -> printfn "c=%d" v)
    0
