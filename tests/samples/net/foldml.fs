[<EntryPoint>]
let main argv =
    let xs = [1; 2; 3]
    let r = List.foldBack (fun x acc ->
                let y = x * 2
                let z = y + 1
                acc * 10 + z) xs 0
    let s = List.fold (fun acc x ->
                let d = x * x
                acc + d) 0 xs
    printfn "r=%d s=%d" r s
    0
