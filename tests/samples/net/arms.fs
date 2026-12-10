let classify n =
    match n with
    | 0 ->
        printfn "zero"
        printfn "  (nothing)"
    | x when x < 0 ->
        let a = -x
        printfn "negative %d" a
    | _ ->
        let mutable s = 0
        for i in 1 .. n do
            s <- s + i
        printfn "positive sum=%d" s

[<EntryPoint>]
let main argv =
    classify 0
    classify (-3)
    classify 4
    0
