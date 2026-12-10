let square x = x * x

let add (a: int) (b: int) = a + b

[<EntryPoint>]
let main argv =
    let mutable total = 0
    for i in 1 .. 5 do
        total <- total + square i
    let mutable n = 3
    while n > 0 do
        printfn "n=%d" n
        n <- n - 1
    if total > 50 then
        printfn "big %d" total
    else
        printfn "small %d" total
    printfn "sum=%d" (add 2 3)
    0
