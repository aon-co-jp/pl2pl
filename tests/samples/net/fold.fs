let add a b = a + b

[<EntryPoint>]
let main argv =
    let xs = [2; 4; 6; 8]
    let total = List.fold (fun acc x -> acc + x) 0 xs
    let prod = List.fold (fun acc x -> acc * x) 1 xs
    printfn "total=%d prod=%d" total prod
    List.iter (fun x -> printfn "item %d" x) xs
    xs |> List.map (fun x -> x / 2) |> List.iter (fun x -> printfn "half %d" x)
    0
