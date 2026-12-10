let square x = x * x

[<EntryPoint>]
let main argv =
    let xs = [3; 1; 4; 1; 5]
    let mutable t = 0
    for x in xs do
        t <- t + square x
    printfn "t=%d" t
    printfn "sum=%d len=%d" (List.sum xs) (List.length xs)
    printfn "max=%d min=%d" (List.max xs) (List.min xs)
    0
