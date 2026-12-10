let safeDiv a b =
    match b with
    | 0 -> None
    | _ -> Some (a / b)

[<EntryPoint>]
let main argv =
    let a = Option.defaultValue 0 (Option.map (fun v -> v * 10) (safeDiv 9 3))
    let b = safeDiv 1 0 |> Option.map (fun v -> v + 1) |> Option.defaultValue -1
    printfn "a=%d b=%d" a b
    let xs = [1; 2; 3]
    let digits = List.foldBack (fun x acc -> acc * 10 + x) xs 0
    let left = List.fold (fun acc x -> acc * 10 + x) 0 xs
    printfn "foldBack=%d fold=%d" digits left
    0
