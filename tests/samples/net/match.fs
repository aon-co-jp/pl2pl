let classify n =
    match n with
    | 0 -> printfn "zero"
    | 1 | 2 -> printfn "small %d" n
    | x when x < 0 -> printfn "neg %d" x
    | _ -> printfn "many %d" n

[<EntryPoint>]
let main argv =
    for i in -1 .. 4 do
        classify i
    0
