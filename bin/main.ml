(** Euclidean gcd of a & b. *)
let rec gcd a b = if a = 0 then b else if b = 0 then a else gcd b (a mod b)

(** Given a ratio [n/d], reduce as much as possible. *)
let rec reduce (n, d) =
  let g = gcd n d in
  if g = 1 then (n, d) else reduce (n / g, d / g)

(** Aspect ratio (H:W) of an image file *)
let aspect_ratio fn =
  let h, w = ImageLib_unix.size fn in
  reduce (h, w)

(** Build a list of tuples of image filenames and aspect ratios. *)
let build_list dir_path =
  Sys.readdir dir_path
  |> Array.fold_left
       (fun acc filename ->
         let full_path = Filename.concat dir_path filename in
         (full_path, aspect_ratio full_path) :: acc)
       []

(** Return all unique aspect ratios from a (filename,ratio) list *)
let unique_ratios ls = ls |> List.map snd |> List.sort_uniq Stdlib.compare

(** Given the tuple list of (filename,ratio) creates subdirectories of each
    unique aspect ratio and move each image into its corresponding directory. *)
let move_sorted_files (ls : (string * (int * int)) list) =
  List.iter
    (fun (path, (h, w)) ->
      Filename.(
        let parent = dirname path in
        let filename = basename path in

        let ratio_dir = Printf.sprintf "%dx%d" w h in
        let new_dir = Filename.concat parent ratio_dir in
        let new_path = Filename.concat new_dir filename in

        Sys.(
          if not (file_exists new_dir) then mkdir new_dir 0o755;
          rename path new_path)))
    ls

(** Print each ratio tuple on a new line. *)
let print_ratios =
  List.iter (fun (w, h) -> Printf.printf "\x1b[34m  %dx%d\x1b[0m\n" w h)

(** If user agrees, return [true] *)
let get_confirmation () : bool =
  print_endline "Proceed? Y/N";
  flush stdout;
  let rec ask_loop () =
    let input = read_line () in
    match input |> String.trim |> String.lowercase_ascii with
    | "y" | "yes" -> true
    | "n" | "no" -> false
    | _ ->
        print_endline "Please enter Y/n";
        ask_loop ()
  in
  ask_loop ()

let () =
  let target_dir = try Sys.argv.(1) with _ -> exit 1 in
  let file_list = build_list target_dir in
  let ratios = unique_ratios file_list in
  print_endline "Will create these subdirectories:";
  print_ratios ratios;
  if get_confirmation () then (
    print_endline "Moving...";
    move_sorted_files file_list)
  else print_endline "\x1b[31mCancelled\x1b[0m";
  print_endline "\x1b[32mDone!\x1b[0m"
