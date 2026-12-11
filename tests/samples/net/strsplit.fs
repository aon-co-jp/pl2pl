[<EntryPoint>]
let main argv =
    let words = ["red"; "green"; "blue"]
    let joined = String.concat ", " words
    printfn "%s" joined
    let parts = "a,b,c,d".Split(',')
    printfn "%d" (Array.length parts)
    for p in parts do
        printfn "[%s]" p
    printfn "%s" (String.concat "-" parts)
    0
