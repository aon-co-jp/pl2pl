[<EntryPoint>]
let main argv =
    let xs = [5; 3; 8; 3; 1; 8; 2]
    let a = List.distinct xs
    let b = List.sortBy (fun x -> x % 3) xs
    let c = List.sortByDescending (fun x -> x) (List.distinct xs)
    let d = xs |> List.sort |> List.rev
    List.iter (fun x -> printf "%d " x) a
    printfn ""
    List.iter (fun x -> printf "%d " x) b
    printfn ""
    List.iter (fun x -> printf "%d " x) c
    printfn ""
    List.iter (fun x -> printf "%d " x) d
    printfn ""
    0
