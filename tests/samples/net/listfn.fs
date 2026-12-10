let triple x = x * 3

[<EntryPoint>]
let main argv =
    let xs = [1; 2; 3; 4; 5; 6]
    let ys = List.map triple xs
    let evens = xs |> List.filter (fun x -> x % 2 = 0)
    let sq = List.map (fun x -> x * x) evens
    printfn "ys=%d evens=%d sq=%d" (List.sum ys) (List.length evens) (List.sum sq)
    for y in sq do
        printfn "%d" y
    0
