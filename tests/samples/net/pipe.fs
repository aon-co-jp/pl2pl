let double x = x * 2
let add (a: int) (b: int) = a + b

[<EntryPoint>]
let main argv =
    let r = 5 |> double |> add 1
    printfn "r=%d" r
    let mutable s = 0
    for i in 1 .. 4 do
        s <- s + (i |> double)
    printfn "s=%d" s
    0
