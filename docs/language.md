# The Nozomi Language

This page has all of Nozomi, in the order in which you need it. [The tour](tour.md) is shorter.
If you come from another language, look at [habits that give errors](#habits-that-give-errors)
first. If you know Rust, most things work as there, with the spelling below: one owner
for each value, traits, `Option` and `Result`, no garbage collector and no exceptions.

The tests run each program here, and the text below it is what it prints.

## How to Work

`nozomi new name` starts a project, and `nozomi init` makes one of this folder.
In it `run`, `build` and `check` take `src/main.nz` and need no file.

1. Write the program.
2. `nozomi check file.nz`: every error and warning. `--json` gives a line of
   JSON for each.
3. `nozomi fix file.nz`: makes the fixes that need no decision.
4. `nozomi explain code`: more about one error, such as `use-after-move`.
5. `nozomi run file.nz`, or `nozomi build file.nz` for a fast program.
6. `nozomi test`: runs the tests in this folder.
7. `nozomi fmt file.nz`: there is one spelling for everything, and this knows it.

Write `???` where you don't know what to put: the error says which type fits
there. `nozomi types file.nz` shows every type that was inferred.

## A Whole Program

```fsharp
/// Why an order can't be read.
enum Problem
  | Empty
  | BadPrice String

struct Order deriving Clone, Debug
  name: String
  price: u32

impl Order
  let parse (line: &String) : Result<Self, Problem> =
    fail .Empty if line.trim.is_empty
    let (name, price) = line.split_once "=" |> .unwrap_or (line, "0")
    let Ok price = price.parse else fail .BadPrice price.clone
    Ok Self { name: name.clone, price }

  let is_big &self = self.price > 100

impl Display for Order
  let fmt &self = "#{self.name} for #{self.price}"

let read_all text =
  let mut orders = Vector.new
  for line in text.lines
    orders.push (try Order.parse line)
  Ok orders

let main () =
  for text in ["tea=5\nlamp=250", "tea=x"]
    match read_all text with
      | Ok orders ->
        for order in orders.filter .is_big
          print order
        print "#{orders.len} orders, #{orders.map .price |> .sum} in total"
      | Err .Empty -> print "an empty line"
      | Err (.BadPrice price) -> print "#{price:?} isn't a price"
```

```text
lamp for 250
2 orders, 255 in total
"x" isn't a price
```

## Functions and Calls

- `let` defines everything. Blocks are indented by 2 spaces, and the last line
  is the result. There are no braces, semicolons or `return` at the end.
- A call is `f a b`. Put parentheses around an argument that is a call itself:
  `f (g a) b`.
- A function without arguments is `let greet () = …`, and is called by its name:
  `greet`. The same goes for methods: `xs.len`, `text.trim`.
- Types can mostly be left out. Whole numbers have no default type: if nothing says which
  one it is, write `5u32`. Floats are `f64`, or `2.5f32`. Numbers can be `1_000`, `0xff`,
  `0o17`, `0b1010` or `1e-5`, and a character `'\u{41}'`.
- `~name` is a named argument, `~(name = 3)` has a default.
- `const LIMIT = 3` at the top of a file is [a constant](#constants).

```fsharp
let area width height : u32 = width * height

let greet name ~(greeting = "Hello") = "#{greeting}, #{name}!"

let twice<T> (f: T -> T) x = f (f x)

let main () =
  print (area 3 4)
  print (greet "Ada")
  print (greet "Ada" ~greeting:"Hi")
  print (twice (fun n -> n * 3) (area 1 2))
```

```text
12
Hello, Ada!
Hi, Ada!
18
```

A function that calls itself as its last step goes on as a loop, however often it does:
`let count n sum : u64 = if n == 0 then sum else count (n - 1) (sum + n)`, or
`x == 0 || f (x - 1)`. It stays a call in an `async` function, after `try`, and if something
here has to outlast it: a value whose end can be seen (a file, a lock, a type with an
`impl Drop`), a variable that an argument borrows, or a `&mut` value that another arm of
the same `match` replaces.

After a call, use `|>` to go on with its result: `text.split "," |> .len`. In a
chain over several lines, each line starts with its `.method`. What stands on the left runs
first: in `next_word () |> steps[i]`, `next_word` runs before the step is looked up.

Short ways to write a function: `.name` is `fun x -> x.name`, `.1` gives a part
of a tuple, `_ * 2` is `fun x -> x * 2`, `(+)` adds, and `f >> g` is first `f`,
then `g`. If a call gives one of them, as in `above 3 >> g`, it runs once, when the
new function is made.

```fsharp
let main () =
  let words = "the cat and the bird".split " "
  let lengths =
    words
      .filter (_ != "the")
      .map .len
  print "#{lengths:?}, #{lengths.fold 0 (+)} letters"
  print "#{words.enumerate.map (fun (i, word) -> "#{i}#{word}") |> .join " "}"
  let shout = String.trim >> String.upper
  print (shout " hey ")
```

```text
[3, 3, 4], 10 letters
0the 1cat 2and 3the 4bird
HEY
```

## Text

`"#{x}"` puts a value in text. Like `print x`, it needs `Display`; `#{x:?}` shows
any value. Formats are as in Rust: `#{n:>5}`, `#{n:03}`, `#{n:x}`, `#{n:X}`,
`#{price:.2}`. A `:` right after `~name` gives the label its value:
`#{area ~side:n:>5}`.
Raw text is `r"\d+"`. A byte can be compared with a written ASCII character, also in a
pattern: `text.bytes[0] == '*'`.

Text can span lines. The indentation that its lines share isn't part of it, and
neither are the line breaks next to the quotes.

```fsharp
let main () =
  let price = 3.14159
  let names = ["Ada", "Bob"]
  print "#{price:.2} #{names:?} #{names.join " and "}"
  let text =
    "
    Dear Ada,
      hello
    "
  print text
```

```text
3.14 ["Ada", "Bob"] Ada and Bob
Dear Ada,
  hello
```

## Conditions and Loops

`if … then … else` gives a value. A line with `if` always has `then`, and one with
`match` always has `with`, also when a block follows. Loops have no such word.
`continue` goes on with the next round and `break` stops, and both can take an `if`
behind them, like `return` and `fail`. Nothing else can.

```fsharp
let first_even (numbers: &Vector<u32>) =
  for n in numbers
    return Some n if n % 2 == 0
  None

let main () =
  let mut total: u32 = 0
  for n in 0..10
    continue if n == 3
    break if n > 5
    total += n
  let size = if total > 10 then "big" else "small"
  print "#{total} is #{size}"
  while total > 5
    total /= 2
  let mut scores: Vector<u32> = [1, 3, 8]
  for mut score in scores
    score *= 10
  print "#{total} #{scores:?} #{first_even scores:?}"
  if total > 10 then
    print "a lot"
    total = 0
  else if total > 2 then
    print "some"
  else
    print "few"
  while true
    let Some score = scores.pop else break
    print score
```

```text
12 is big
3 [10, 30, 80] Some 10
some
80
30
10
```

The bits are `&&`, `||`, `^`, `!`, `<<` and `>>` on numbers, the same operators
as for `bool`. `<<` stops the program if a bit that is set falls out: `<<%` lets it.

## Types, `match` and Traits

```fsharp
enum Shape
  | Circle f64
  | Box { width: f64, height: f64 }
  | Line f64 f64
  | Point

trait HasArea
  val area : &self -> f64
  default val describe : &self -> String
  let describe &self = "area #{self.area:.1}"

impl HasArea for Shape
  let area &self =
    match self with
      | .Circle radius -> f64.PI * radius * radius
      | .Box { width, height } -> width * height
      | .Line _ _ | .Point -> 0.0

struct Field deriving Clone
  side: f64
  name: String

impl HasArea for Field
  let area &self = self.side * self.side

let largest<T: HasArea> (shapes: &Vector<T>) = shapes.map .area |> .fold 0.0 f64.max

let total (shapes: &[&dyn HasArea]) =
  let mut sum = 0.0
  for shape in shapes
    sum += shape.area
  sum

let main () =
  let shapes: Vector<Shape> = [.Circle 1.0, .Box { width: 2.0, height: 3.0 }, .Line 1.0 2.5, .Point]
  print "#{largest shapes} #{shapes[0].describe}"
  let field = Field { side: 2.0, name: "north" }
  let bigger = { field with side: 3.0 }
  print "#{bigger:?} #{total [dyn &shapes[1], dyn &bigger]}"
```

```text
6.0 area 3.1
Field { side: 3.0, name: "north" } 15.0
```

- `deriving` writes `Eq`, `Ord`, `Hash`, `Copy`, `Clone`, `Debug` and `Default`
  for a type whose parts have it. `Settings.default` has empty and zero fields,
  and `{ Settings.default with port: 80 }` changes some.
- `{ order with count: order.count + 1 }` takes the old record. Its new fields come first, so
  they can read the old record and take the fields that they replace, as in
  `{ pair with left: pair.right, right: pair.left }`. As in `Order { name, price }`, a name alone
  is a field with the value of that name: `{ order with price }`.
- A type can contain itself, as a tree does. Each such value then has its fields in memory of
  their own, and `match move` uses that again for a new value of the same variant:
  `| .Add a b -> .Add (simplify a) (simplify b)` asks for no memory.
- A trait can have a function without `self`, `val zero : () -> Self`. In
  `<T: Default>` it is called on the type: `T.default`.
- Two traits can give a type a method of the same name. Then `kettle.level` is an error, and
  `Heat.level kettle` says which one is meant. A method of the type itself comes before both.
- A trait can have an associated type: `trait Named` with `type Tag: Display` and
  `val tag : &self -> Self.Tag`. Each `impl` says `type Tag = u32`, and `N.Tag` names it
  for `<N: Named>`.
- A variant is written with its dot, `.Point`, or with its type, `Shape.Point`. Its
  values follow it as in a call, without commas. In a pattern, `Shape.Point` also says
  that the value is a `Shape`.
- Patterns: `| 0 -> …`, `| 1..=9 -> …`, `| 'a'..='z' | '_' -> …`, `| n when n > 9 -> …`,
  `| "a" | "b" -> …`, `| (x, _) -> …`, `| Some (.Circle r) -> …`, `| _ -> …`. Every case
  must be covered, and an arm that can't match is an error. With `|` and a `when`, each side
  that fits is tried in turn, until the `when` is true.
- A `let`, a `for` and a parameter take a pattern too, also with `|` if each side has the
  same names: `let (.Circle r | .Ring r) = shape else return`. What a `let` pattern leaves
  out, as in `let (a, _) = pair ()`, lives until the end of the block too, and ends after its
  names. A `&` stands in the type of a name and never before the name: `(name: &String)`.
- A Vector has patterns for its length: `| [] -> …`, `| [x] -> …`, `| [first, .., last] -> …`.
  `..rest` gives a name to [what is left](#the-rest-of-a-vector).
- `type Row = Vector<u32>` is another name for a type. `type UserId = distinct u64`
  is a type of its own, which can't be mixed up with an `OrderId`: make one with
  `UserId.from 5`, and `id.value` is the number in it.
- `if let Some x = place then …` and `let Some x = place else return` take one
  case.

`for` loops over a type of your own that is an `Iterator`, or that has an
`iter &self` which gives something to loop over:

```fsharp
struct Path
  steps: Vector<i32>

/// Each place on a path, from the start.
struct Places
  path: &Path
  at: usize
  place: i32

impl Path
  let iter &self = Places { path: &self, at: 0, place: 0 }

impl Iterator for Places
  type Item = i32

  let next &mut self =
    let step = try self.path.steps.get self.at
    self.at += 1
    self.place += step
    Some self.place

let main () =
  let path = Path { steps: [5, -2, 4] }
  for place in path
    print place
  print "#{path.max:?} #{path.count}"
```

```text
5
3
7
Some 7 3
```

Such a type also has the methods of a chain, like the `max` here: `map`, `filter`,
`sum`, `take_while`, and so on.

`deriving Ord` compares field by field and brings `Eq` with it. For another
order, write the `cmp` yourself: it gives a number below zero when `self` comes
first. Everything with an order has `cmp`, so it is also what `sort_with` takes. In
`sort_by`, `max_by`, `min_by` and `top_by`, a field as in `tasks.sort_by .name` is only lent, so no
text is copied. Any other key can be a borrow too: `tasks.sort_by fun t -> (&t.name, t.hours)`.

```fsharp
struct Task deriving Debug
  name: String
  priority: u32

/// The most important comes first.
impl Ord for Task
  let cmp &self other = other.priority.cmp self.priority

let main () =
  let mut tasks = [Task { name: "rest", priority: 1 }, Task { name: "work", priority: 2 }]
  tasks.sort
  print "#{tasks:?}"
  tasks.sort_with fun a b -> a.name.cmp b.name
  print tasks[0].name
```

```text
[Task { name: "work", priority: 2 }, Task { name: "rest", priority: 1 }]
rest
```

## Constants

`const` gives a name to a value that is known before the program runs, at the top of a file or
in a function. It can hold a number, text, a Vector, a tuple, a struct, a variant or a `fun`,
and can be worked out from other constants, with operators, `if` and the methods of numbers and
text. It never changes. The type can be written, as in `const NAMES: Vector<String> = []`.

```fsharp
struct Size deriving Debug
  width: u32
  height: u32

const SECONDS = 60u32 * 60
const COLORS = ["red", "green"]
const SMALL = Size { width: 10, height: SECONDS / 600 }
const TITLE = "#{COLORS.len} colors"

let main () = print "#{SMALL:?} #{TITLE}: #{COLORS.join ", "}"
```

```text
Size { width: 10, height: 6 } 2 colors: red, green
```

A constant is there for ever, and so are its parts: a borrow of one can be kept in a struct or
returned, also by a function that borrows nothing. With `&String` in the written type, what
`find`, `get` or `first` give is a borrow too, not a copy. To change a copy of it, give that a
name first, as in `let mut names = NAMES`. A constant with an `Atomic` needs `let count = COUNT`
also to be read.

```fsharp
const SIGNS: [&String; 3] = ["==", "+", "-"]

let sign_in (text: &String) : &String? = SIGNS.find fun sign -> text.contains sign

let first_sign () : &String = SIGNS[0]

let main () = print "#{sign_in "1 + 2":?} #{first_sign}"
```

```text
Some "+" ==
```

The `3` in such a type says how many values the constant has, so the list beside it needs as many.
It is a whole number, or the name of a `const` that is one.

`nozomi check` works out each constant, also one that nothing uses: `const FREE = SEATS - 6` is an
error if `SEATS` is a `u32` and 5. What only the program itself can work out, such as
`"-".repeat 80`, is made when it starts, and in a function where the `const` stands.

What makes a constant can't reach outside the program: it can't print, read input or files, or
ask for the time, a random number or the environment, also not in a function that it calls. Do
that in `main` and pass the value along.

A constant can't call a function that is written in Nozomi, yours or one of the library such as
`Set.new`, except the `from` of a `distinct` type. Write a function in its place: `let seen () : Set<u32> = Set.new`.
In a function, a `const` can't use the variables around it either: that is a `let`, and `nozomi fix` writes it.
It can call [some functions of Rust crates](rust-crates.md#constants).

## Ownership

As in Rust, a value moves when it is passed on, and `&` or `&mut` borrows it. The
differences:

- `text.len` and `sum xs` borrow by themselves when the parameter is a `&`. You
  write only `&mut`: `fill &mut xs`. A value that keeps a `&mut` needs it too, with and
  without a written type: `Log { lines: &mut lines }` and `(&mut line, 1)`.
- A parameter `(item: T)`, or one without a type, is a `&mut` when the call writes one: with
  `add &mut n`, an `x += 5` in `let add x` changes `n`, and what a function gives can still
  change it too. The same goes for `let f = fun x -> …` and `f &mut n`. Where a call can't
  know the `fun`, as for one in a field, write `fun (x: &mut u32) -> …`.
- There are no lifetimes to write, no `*` to read a borrow, and no `ref`. A name
  bound through `&mut` is the place itself: `x += 1` changes it. In a new value, as in
  `seen.push x` or `Some x`, such a name for a number is a copy.
- A method borrows only the fields of `self` that it uses: in
  `for order in self.orders`, `self.note "…"` can change `self.log`.
- `for x in xs` borrows. `for x in move xs` takes the items out. In a chain, `move` stands at
  the value: `for (x, y) in (move xs).zip ys`.
- Text in quotes is a `String`, and there is no `&str`.
- A part of something is always lent, and a copy is always written `.clone`. See
  [Parts](#parts).
- `xs[i]` stops the program when `i` doesn't exist; `xs.get i` gives an Option.

```fsharp
struct Counter
  counts: Map<String, u32>

impl Counter
  let new () = Self { counts: Map.new }

  let add &mut self (word: String) =
    self.counts[word] += 1

let add_all (counter: &mut Counter) text =
  for word in text.words
    counter.add word.clone

let main () =
  let mut counter = Counter.new
  add_all &mut counter "to be or not to be"
  let mut words = Vector.new
  for (word, count) in move counter.counts
    words.push "#{word}#{count}"
  words.sort
  print words.len
  print "#{words:?}"
```

```text
4
["be2", "not1", "or1", "to2"]
```

`map[key] += 1` starts at 0, and `map[key].push x` at an empty Vector. So does each method
that adds something, such as `insert`, `extend` or `push_front`, for what the map holds, and
`days[city][kind] += 1` makes the map in between. `pop`, `remove` and `clear` need a key that
is there. `map[key] = x` puts something in. The key is worked out before `x`, and so is the
index in `xs[i] = x`, also with `+=` and the like. Reading is `map.get key`, which gives an
Option. To change what is there, write `if let Some p = map.get_mut key then p.score += 1`: it
adds no key, and nothing else can use the map until the last use of `p`.

What a borrow holds can't be given away: `pairs.map fun p -> p.1.clone`, and
`self.names.first.unwrap.clone`. An Option behind a borrow lends what is in it to `map`, as
in `self.title.map .len`. `pair.clone` copies all parts of a tuple. A value that you
go on using after passing it to something that takes it needs a `.clone` too.

### Parts

What gives a part of a text or a Vector copies nothing. A written type doesn't change
that: only `.clone` makes a copy.

| Lent | A copy |
| --- | --- |
| `line.trim` is a `&String` | `line.trim.clone` |
| `text.get (2..5)` and `line.strip_prefix "#"` are a `&String?` | `text.get (2..5) \|> .map .clone` |
| `text.words`, `text.lines` and `text.split ","` are a `Vector<&String>` | `text.words \|> .map .clone` |
| `line.split_once "="` is a `(&String, &String)?` | `.clone` on each side that you keep |
| `&xs[2..5]` | `xs[2..5].clone` |
| `tasks.sorted` and `tasks.take 2` are a `Vector<&Task>` | `tasks.sorted \|> .map .clone` |
| `ages.keys` is a `Vector<&String>`, and `counts.top 3` a `Vector<(&String, u32)>` | `ages.keys \|> .map .clone` |
| `these.union those` is a `Set<&String>` | `these.union those \|> .map .clone \|> .to_set` |
| `text.bytes` | `text.bytes.clone` |

Parts can be kept in a list, a Map or a struct with a `&String`:

```fsharp
struct Entry
  level: &String
  message: &String

let read (line: &String) : Entry? =
  let (level, message) = try line.split_once " "
  Some Entry { level, message: message.trim }

let main () =
  let log = "info  started\nerror disk is full\nerror no network"
  let mut errors = []
  for line in log.lines
    if let Some entry = read line then
      if entry.level == "error" then errors.push entry.message
  let mut name = " Ann "
  name = name.trim.clone
  print "#{errors:?} #{name}"
```

```text
["disk is full", "no network"] Ann
```

A part is right for as long as what it is a part of is there and stays the same. The
compiler checks that, says where it goes wrong, and `nozomi fix` writes the `.clone` that is
missing. These need one:

- `text = text.trim.clone`, as the old text is gone after it. `let text = text.trim` needs
  none.
- A text of its own on the other side: `if is_short then name.trim.clone else "#{name}…"`.
- A field, a list or a result that is a `String`. A function that gives a part says so:
  `let first (line: &String) : &String = line.trim`.
- What outlives the text, such as a part of a `line` that a loop makes in each round.

`let part = xs[2..5]` is an error, like `let name = names[0]`: write `&xs[2..5]` or
`xs[2..5].clone`.

`sort`, `sort_by`, `sort_with`, `reverse`, `swap` and `fill` can also change only a part of a
Vector, and nothing is copied for it. So can `par_sort` and [its two siblings](#threads). The indices of `swap` count from the start of the part:

```fsharp
let main () =
  let mut scores = [9u32, 4, 7, 1, 8]
  scores[1..].sort
  print "#{scores:?}"
  scores[..3].reverse
  scores[3..].swap 0 1
  print "#{scores:?}"
```

```text
[9, 1, 4, 7, 8]
[4, 1, 9, 8, 7]
```

A Rust function that takes a `&mut [T]` gets a part as `&mut scores[1..]`, right in the call.
Such a part can't have a name, and a function of your own can't take it: give that the whole
Vector and the range, as in `let sort_part (xs: &mut Vector<u32>) (part: Range<usize>) =
xs[part].sort`.

The methods of a Vector lend its items in the same way, so `tasks.sorted` is a
`Vector<&Task>`, and `tasks.max_by .hours` is a `&Task?`. What should last longer than
`tasks`, or change on its own, is a copy, and `|> .map .clone` makes it. Where nothing needs
the list any more, `move` gives the items away and copies nothing:

```fsharp
struct Task deriving Debug
  name: String
  hours: u32

struct Plan deriving Debug
  long: Vector<Task>

let main () =
  let tasks = [Task { name: "sew", hours: 3 }, Task { name: "cook", hours: 1 }]
  // Lent: no task is copied.
  for task in tasks.top_by 2 .hours
    print task.name

  let plan = Plan { long: tasks.filter (fun t -> t.hours > 2) |> .map .clone }
  let (short, long) = (move tasks).partition fun t -> t.hours < 3
  print "#{plan.long.len} #{short:?} #{long.len}"
```

```text
sew
cook
1 [Task { name: "cook", hours: 1 }] 1
```

- `keys`, `values`, `to_vector` and `top` of a Map, and `to_vector`, `union`, `intersection`
  and `difference` of a Set do the same. `(move ages).keys` gives the keys themselves, and
  `(move these).union (move those)` a `Set<String>`.
- A loop over `ages.keys |> .map .clone` can change `ages`, as it has copies of the keys.
- Items that a chain has made move on: `names.map .upper |> .sorted` is a `Vector<String>`.
- A function that ends in `tasks.sorted`, with a `tasks` of its own, gives the items away.
- Numbers and other values that are as cheap to copy as a borrow stay values:
  `[3, 1].sorted` is a `Vector<u32>`.
- `xs.chunks 2` and `xs.windows 2` give parts such as `&xs[0..2]`, also of numbers. After a
  step of a chain there is no list to lend from, so `chunks` gives lists of their own.
  `windows` has to copy there, as an item is in more than one window.
- `xs.chunk_by same` gives the runs of neighbours that belong together, as parts of `xs`.
  The function `same` gets two neighbours and says whether they stay together. After a step
  of a chain, `chunk_by` gives lists of their own, as `chunks` does.

- `xs.chain ys` needs the same kind of items on both sides, all lent or all given. For a mix,
  copy one side: `(names.map .clone).chain new_names`.

There is one exception, for Maps: in `counts[word] += 1` and `groups[word].push x`, a key
that is lent is copied if it is new.

### The rest of a Vector

In a pattern, `..` stands for any number of items, also for none, and `..rest` gives them a name:

```fsharp
let sum (xs: &Vector<i64>) : i64 =
  match xs with
    | [] -> 0
    | [x, ..rest] -> x + sum rest

let is_same_backwards (letters: &Vector<char>) : bool =
  match letters with
    | [first, ..middle, last] -> first == last && is_same_backwards middle
    | _ -> true

let main () =
  let scores = [3, 4, 5]
  print "#{sum scores} #{is_same_backwards "level".chars.collect}"
  let [..start, last] = scores else return ()
  print "#{start:?} #{last}"
```

```text
12 true
[3, 4] 5
```

`rest` is a `&Vector<i64>`, as `&xs[1..]` is, so nothing is copied, and `rest.clone` makes a
Vector of its own. A list pattern has one `..` at most. `match move xs` and `match &mut xs`
can't name it: take the end off with `xs.split_off 1`, or change it with `xs[1..].sort`. The
items can change there: `if let [first, .., last] = &mut xs then` has two places in `xs`.

### Chains

- The steps of a chain are lazy: in `xs.map f |> .filter g |> .first`, each item goes
  through all steps before the next one starts, and no Vector is made in between, also
  not in `ys.extend (xs.map f)`. When the answer is known, no more items are asked for.
  Only `sorted`, `top`, `group_by`, `to_set` and `clone` collect all items of
  the steps before them first, and so does `reversed` after a step. Right after
  a Vector or a range, as in `for i in (0..n).reversed`, it starts at the end. A name for
  a step, `let ys = xs.map f`, makes it a Vector.
- `xs.lazy` starts a chain that a name can keep: after `let big = xs.lazy.filter f`, no step
  has run yet. `for x in big`, `big.sum` or `big.collect` runs them, and more steps can
  follow first, as in `big.map g |> .sum`. No Vector is made in between. That uses `big`
  up. To run it twice, start with `big.clone.sum`. That works for a chain that starts at a
  range, or at a Vector or a Map that stays, if no step changes or owns something. What the
  steps borrow can't change until they are done.
  A function can take such a chain and give one. Its type is `Lazy<T>`, or `Lazy<&T>` for items
  that are borrowed: see [Chains between functions](#chains-between-functions).

### A chain with a state

`fold` and `reduce` make one value of all items, and `reduce` starts with the first of them, so
it gives an Option. `scan` gives an item for each item: its function gets the state and the
item, and gives the next state and the new item. Like the other steps, it makes no Vector:

```fsharp
let main () =
  let paid = [30i64, 20, 45]
  let sums = paid.scan 0 (fun sum x -> (sum + x, sum + x)) |> .collect
  print "#{sums:?} #{paid.reduce i64.max:?}"

  let more = [5i64]
  for x in paid.chain more |> .inspect (fun x -> print "next: #{x}") |> .take_while (fun x -> x > 10)
    print "got #{x}"

  let (names, ages) = [("Ann", 31u32), ("Bo", 27)].unzip
  print "#{names:?} #{ages:?}"
```

```text
[30, 50, 95] Some 45
next: 30
got 30
next: 20
got 20
next: 45
got 45
next: 5
["Ann", "Bo"] [31, 27]
```

### Chains between functions

A function can take a lazy chain and give one, so parts of a chain can have a name:

```fsharp
struct Order
  total: f64
  is_active: bool

let active (orders: &Vector<Order>) : Lazy<&Order> = orders.lazy.filter .is_active
let with_tax (totals: Lazy<f64>) (rate: f64) : Lazy<f64> = totals.map move fun t -> t * rate

let main () =
  let orders = [Order { total: 10.0, is_active: true }, Order { total: 5.0, is_active: false }]
  let totals = active orders |> .map .total
  print (with_tax totals 1.25).sum
```

```text
12.5
```

- The steps of all these functions run together, as in one chain that is written in one place.
  No Vector is made in between.
- The type says whether the items are borrowed: `Lazy<&Order>` or `Lazy<f64>`. Without a
  written type, a function can't give a chain whose items are borrowed.
- A `fun` in a chain that a function gives needs `move` if it uses a parameter.
- What the chain borrows can't change while the chain is there, and a chain is used once:
  `.clone` gives a second run, also inside the function that takes it.
- A chain can't be in a field, a tuple, a Vector or another value yet. A method of a trait, an
  `async` function and a function that calls itself can't take or give one, and an `if` can't
  choose between two. There, make a Vector with `.collect`.

### Giving a collection back

`inserted`, `removed` and `updated` of a Map and a SortedMap, `inserted` and `removed` of a Set,
and `pushed` and `replaced` of a Vector take the collection, change it in its place and give it
back. They copy nothing, and fit where a function gives the next value, as in a `fold`:

```fsharp
let main () =
  let words = ["tea", "milk", "tea"]
  let counts: Map<&String, u32> = words.fold Map.new fun counts word ->
    counts.updated word fun n -> n.unwrap_or 0 + 1

  let prices = Map.new.inserted "tea" 3u32 |> .inserted "milk" 2 |> .removed "milk"
  let sizes = [1u32, 2].pushed 3 |> .replaced 0 9
  print "#{counts.to_vector:?} #{prices.to_vector:?} #{sizes:?}"
```

```text
[("tea", 2), ("milk", 1)] [("tea", 3)] [9, 2, 3]
```

The function of `updated` gets the old value, or `None` if the key is new. The old name is gone
after such a call, as after any move: `let ages = ages.inserted "bo" 4`. In a loop with a
`let mut`, `counts[word] += 1` is shorter.

### Taking a value out

To take a value out of something that is only borrowed, leave another in its place.
`replace` puts a value there and gives the old one, and needs no `use`. For an Option
there is `.take`, which leaves `None`:

```fsharp
struct Queue
  waiting: Vector<String>
  next: String?

let take_all (q: &mut Queue) : Vector<String> =
  replace &mut q.waiting []

let main () =
  let mut q = Queue { waiting: ["ann", "bob"], next: Some "cy" }
  let first = q.next.take
  let all = take_all &mut q
  print "#{first:?} #{q.next:?} #{all:?} #{q.waiting:?}"
```

```text
Some "cy" None ["ann", "bob"] []
```

The place can be a variable, a field, an item or what a `&mut` borrows. Nothing may
still borrow what is in it.

A borrow can be stored in a struct, an enum, a tuple, a Vector or a Map, and
returned in one. The compiler works out what it borrows from, and refuses the
program when that ends or changes too early. A `&mut` can be stored too: then
nothing else uses the value until the last use of what holds it.

```fsharp
struct Search
  words: &Vector<String>
  found: Vector<&String>

let search (words: &Vector<String>) (size: usize) : Search =
  let mut found: Vector<&String> = []
  for word in words
    if word.len >= size then found.push word
  Search { words, found }

let main () =
  let words = ["to", "become", "or", "not"]
  let long = search words 3
  print "#{long.found:?} of #{long.words.len}"
```

```text
["become", "not"] of 4
```

Inside a value the `&` is written: `[&a, &b]`, `Some &a`,
`if a > b then &a else &b` and `people.map fun p -> &p.name` hold borrows. So
does a `(x: T)` that gets `&a`, if nothing else says that `T` is the value: with
`let wrap<T> (x: T) : T? = Some x`, `wrap &word` is a `&String?`. A function that returns
a borrow says so with `: &T`, and `let mut found = []` needs its type written when it gets borrows.

### Closures

- A closure captures by borrow, and `move fun` takes what it uses. Of a struct or a tuple
  that is only the fields it names: a number that it reads is copied when the `move fun` is
  made, and one that it changes can't be used elsewhere after that. After
  `let age = fun () -> last.age` for a `last` that is a borrow, `last` can get another one, and
  `age` stays with the old one. If the closure gives back `last` itself, that is an error.
- A closure can lend what it is called with, and what is around it:
  `let find = fun name -> people.get name`, or `people.map fun p -> &p.name`. It can't lend
  what it owns or changes, so not after `move`, and no `&mut xs[i]` of an `xs` around it. If
  it can give either, as in `if ok then p else &nobody`, what it is called with has to last
  as long as the closure is used. One that is kept in a value, or given back by a function,
  needs a type that says so: `look: usize -> &Person`.
- A closure can change a variable around it, also when it is passed to a function. It can
  then be in only one place at a time, and a `par for` can't call it.
- A function can be kept in a struct, a Vector or a Map: `run: &Request -> Response`, or
  `[fun x -> x + 1, fun x -> x * 2]`. Call a field as `h.run &request`.
  It can give back a borrow of what it is called with, as in `pick: &Person -> &String`,
  but can't keep one: use `.clone`. For the same reason an `edit: &mut Vector<&String> -> ()`
  can sort the Vector or leave out words, but can't put others in.
- A function that keeps one it was given takes it: `let listen &mut self (f: u32 -> ()) =
  self.on_click.push f`. To use it in another function that is kept, write `move fun`:
  `let compose (f: u32 -> u32) (g: u32 -> u32) : u32 -> u32 = move fun x -> g (f x)`.
  A call can make the function that a method gets: `xs.filter (above 1)`.

### Borrows in Rare Places

- Nothing in a call can change what the call already borrows: for `f &mut n (g &mut n)`,
  work out `g &mut n` first, in a `let`. The same goes for an index and its Vector. Reading
  is fine: `xs.push xs.len`.
- A pattern only looks at the value that it is for. To change a number through a `&mut`
  in that value, write `if let Some n = move last` or `&mut last`. Without it, `n` is a
  copy, and it is an error to change it. In a pattern for a `&` to an enum of a Rust crate,
  a name with `mut` is a copy that can change, and the enum stays as it is.
- A parameter with a pattern is passed as one with a name: `let first (a, _) = a` takes the
  pair, since it gives a part of it away, and `let grow (a, _) = a.push '!'` changes it.
- `for mut x in xs` changes the items of `xs`. A chain such as `xs.zip ys` gives copies of
  numbers, so there it is an error to change them: write `for i in 0..xs.len`.
  In `for mut x in &xs`, `x` is a borrow, so `x = &other` changes only what `x` stands for.
- What a function gives back from a variable is a borrow of all that the variable ever had.
  After `let mut best = one` and `best = &all[1]`, giving back `best` borrows `one` too. So a
  variable that had a borrow of something in the function can't be given back: use a new name.
- `&*x` lends what `x` leads to, such as the text in a type of a Rust crate. Like `&x`, it is one
  argument: `f &*x y` gives two to `f`. To lend what a call gives, write `f &*(g y)`.

## Errors

- `try x` gives what is in an `Ok` or `Some`, or returns the `Err` or `None`.
- `try x else .Empty` returns this variant instead, and `try x else "no words"` an `Error`
  with the text, or the text if the errors of the function are a `String`. An Option needs
  one of them in a function that gives a Result.
- `try x else wrong line` returns the error that this call gives, as `fail wrong line` does. The
  call only runs if there is an error. An operator or a `|>` can't follow it directly: write
  `(try x else wrong line) + 1`, or `try x else (wrong line |> with_name)`.
- `try` also makes the error that the function returns out of another one, if an enum of yours
  has a variant for it, `| Io IoError from`, or if a crate has
  [an `impl From` for it](rust-crates.md#from-one-error-to-another). Nothing else does.
- `fail error` returns `Err error`. A text is enough for an `Error`: `fail "no words"`.
- A function with a `try` or a `fail` that gives a `Result<(), E>` ends with `Ok ()` by itself.
  `nozomi fmt` takes a written one away after a loop or an assignment. After a call it stays,
  since the call could give a result too.
- A `main` whose result isn't written takes every error, with `try` and with `fail`. So does a
  script. It prints the error and ends with code 1.
- `.unwrap` and `.expect "why"` stop the program.
- `.all_ok` on a `Vector<Result<T, E>>` gives the values, or the first error; `.all_some` on a
  `Vector<T?>` gives the values, or `None`. Both stop at the first one that fails.
- Ignoring a `Result`, or any other value, is an error. `_ = x` ignores it, as in
  `_ = names.pop`. Only an `ignorable val` of an interface needs no `_ =`: `insert` and
  `remove` of a Map, a SortedMap and a Set, as in `seen.insert word`. They can also be one side of an
  `if` or `match` whose other side gives nothing: `if is_new then seen.insert word else print "again"`.
  A `fun` that is written where a function giving `()` is wanted may end in one too:
  `each xs (fun x -> seen.insert x)`.

## Large Files

`Fs.read` gives a whole file. `Fs.open` reads one in parts, each into the same memory, so
its size doesn't matter:

```nozomi
let main () =
  try Fs.write "big.log" "start\nERROR disk\nstop\n"

  let mut file = try Fs.open "big.log"
  let mut part = ""

  while true
    break if (try file.read &mut part).is_empty

    for line in part.lines
      if line.contains "ERROR" then print line

  try Fs.remove "big.log"
```

```text
ERROR disk
```

A part always ends at the end of a line, and is empty after the last one. `file.read_bytes`
fills a `Vector<u8>` with bytes, which may end anywhere, and `file.read_byte_lines` with the
bytes of whole lines. The file closes when it goes out of
scope.

`Fs.open_range path (from..to)` reads only the lines that start in that range of bytes. Of
ranges next to each other, exactly one has each line, so a `par for` can read a large file on
every core.

`Fs.create` makes a file to write in parts. Small ones wait in memory until there are enough
of them:

```nozomi
let main () =
  let mut file = try Fs.create "squares.txt"
  let last: u64 = 100000

  for i in 1..=last
    try file.write "#{i * i}\n"

  try file.flush
  print (try Fs.metadata "squares.txt").size

  try Fs.remove "squares.txt"
```

```text
1053761
```

The rest is written when the file goes out of scope, but nobody hears of an error then, such
as a full disk. So end with `file.flush`. `Fs.append path text` adds to a file at once, as a
log needs it.

## Threads

`par for` runs a loop on every core. The compiler refuses a data race.

```fsharp
let main () =
  let squares: Atomic<u64> = Atomic.new 0
  par for n in 0..1000
    _ = squares.fetch_add (n * n) .Relaxed
  let mut numbers: Vector<u32> = [1, 2, 3]
  par for mut n in numbers
    n *= 2
  print "#{squares.load .Relaxed} #{numbers:?}"
```

```text
332833500 [2, 4, 6]
```

`xs.par_sort`, `xs.par_sort_by key` and `xs.par_sort_with order` do what `sort`, `sort_by` and
`sort_with` do, on all cores. That's worth it from about 50,000 items on: a shorter list, and one
inside a `par for`, takes as long as with `sort`. A long one needs memory for a second list
meanwhile.

## Waiting

`let async` makes a function that can wait. Calling it gives a future, which
does nothing until something awaits it: forgetting that is an error. `await`
comes first, before `try` has a look at the result. A script can `await` too.

```fsharp
let async load (name: String) : Result<String, Stopped> =
  try await Time.sleep (millis 5)
  Ok "page #{name}"

let async count (total: &mut u32) (time: Duration) =
  _ = await Time.sleep time
  total += 1

let async main () =
  let (a, b) = await join (load "a") (load "b")
  print "#{a:?} #{b:?}"
  let pages = await join_all (["x", "y", "z"].map load)
  print pages.len
  match await within (millis 5) (Time.sleep (secs 60)) with
    | Ok () -> print "slept"
    | Err e -> print "stopped: #{e}"
  let mut total: u32 = 0
  await Task.scope fun tasks ->
    for i in 0..3
      let text = "task #{i}"
      tasks.spawn (say text i)
    tasks.spawn (count &mut total (millis 1))
  print total

let async say (text: &String) i =
  _ = await Time.sleep (millis (10 * i))
  print text
```

```text
Ok "page a" Ok "page b"
3
stopped: timed out
task 0
task 1
task 2
1
```

- `Task.scope` ends when all its tasks have ended. A task may borrow what is
  outside the scope, and takes along what the scope made.
- `tasks.spawn` in a scope that ends with a Result (`Ok ()`): the first task that
  fails stops the others, and the scope gives its error.
  `tasks.spawn_isolated` only writes its error to `stderr`.
- Being stopped is an ordinary `Err Stopped.Cancelled` or `Err Stopped.TimedOut` of
  what is waiting, such as `Time.sleep`, so `try` cleans up. From then on every wait gives one at
  once, so a loop has to look at it: `while (await Time.sleep d).is_ok`. There is one exception: a
  [future of a Rust crate](rust-crates.md#stopping-them) has no place for that error. It is
  dropped, and the functions that wait for it end right there.
- `within d f` gives back the same type as `f` and `Stopped` becomes one of its errors, so
  `await within (secs 5) (Http.send "HEAD" url)` gives a `Result<Http.Response, Http.Error>`. What a
  future of a Rust crate gives is put [into a Result](rust-crates.md#stopping-them).
- `join a b` runs two at once, `try_join a b` stops at the first error,
  `join_all xs` takes a Vector, and `race a b` gives the first result and stops the
  other. The type of a future is `async T`.
- All tasks share one thread, so a long calculation stops them all: use `par for`
  for it. A `fun` can't `await`, and an `async` method can't be called through a
  `dyn`.
- A future borrows its arguments until it is awaited or dropped. If a closure owns
  something (`move fun`), a future that it gives can't outlive the closure: leave out the
  `move`. If a closure changes something, `await` each of its futures before the next
  call. `check` refuses both.

## Channels

Tasks hand each other work through a `Channel`. It holds only so many items: `send`
waits for room and `recv` for the next item. All tasks borrow the same one.

```fsharp
let async make (jobs: &Channel<u32>) : Result<(), Channel.Error> =
  for job in 1..=3
    try await jobs.send job
  jobs.close
  Ok ()

let async work (jobs: &Channel<u32>) =
  while true
    select
      | Ok job <- jobs.recv when job > 2 -> print "big job #{job}"
      | Ok job <- jobs.recv -> print "job #{job}"
      | Err _ <- jobs.recv -> break
      | _ <- Time.sleep (secs 5) -> print "still waiting"

let async main () =
  let jobs = Channel.new 10
  _ = await join (make jobs) (work jobs)
```

```text
job 1
job 2
big job 3
```

- After `close`, `send` fails, and `recv` gives what is left and then an error.
- `select` waits for the first of several events and runs its arm: `| pattern <- event`,
  and a condition comes after the event (`when job > 2`). If several are ready, the
  first arm wins. The arms of one event must cover all it can give.
- An event is `recv`, `recv_from`, `accept` or `read`, or a `Time.sleep`. The ones that
  lose have taken nothing. A [function of a Rust crate](rust-crates.md#instead-of-a-macro) can be
  one too, if it loses nothing either: the `recv` of a channel of Tokio, but not its `read_exact`.

## Network

`Net.listen` and `Net.connect` take an address with a port. What they give closes
when it goes out of scope. This server sends back what it gets:

```fsharp
let async serve (listener: &Net.TcpListener) : Result<(), Net.Error> =
  await Task.scope fun tasks ->
    while true
      tasks.spawn_isolated (echo (try await listener.accept))

let async echo (socket: Net.TcpStream) : Result<(), Net.Error> =
  let mut buffer = []
  while true
    let bytes = try await socket.read &mut buffer
    return Ok () if bytes.is_empty
    try await socket.write bytes

let async ask (address: &String) : Result<(), Net.Error> =
  let socket = try await Net.connect address
  try await socket.write_text "hello"
  try socket.finish
  let bytes = try await within (secs 5) socket.read_all
  print "#{String.from_utf8 bytes:?}"
  Err Net.Error.Closed

let async main () : Result<(), Net.Error> =
  let listener = try Net.listen "127.0.0.1:0"
  _ = await try_join (serve listener) (ask listener.address)
```

```text
Some "hello"
```

`read` gives what has arrived, which may be a part of a message, and nothing (an
empty Vector) when the other side has finished. `nozomi guide Net` shows the rest.

For HTTP there is a [package](packages.md#packages-of-nozomi). `try await Http.read url`
gives the text of a page. For many requests to one server, `let client = Http.Client.new`
and `try await client.read url` use the same connection again, which is a lot faster. It
closes with the client, at the end of the scope.

A `Net.UdpSocket` sends datagrams without a connection. Each one arrives as a whole,
or gets lost, so a program that waits for one should use `within`:

```fsharp
let async greet (peer: &String) : Result<(), Net.Error> =
  let socket = try Net.UdpSocket.bind "127.0.0.1:0"
  try await socket.send_to "hello".bytes peer

let async main () : Result<(), Net.Error> =
  let socket = try Net.UdpSocket.bind "127.0.0.1:0"
  try await greet socket.address
  let mut buffer = []
  let (bytes, from) = try await within (secs 5) (socket.recv_from &mut buffer)
  print "#{String.from_utf8 bytes:?} from this computer: #{from.starts_with "127.0.0.1:"}"
  Ok ()
```

```text
Some "hello" from this computer: true
```

## Every Core

A `par for` may `await`: each item has a thread for itself and for the tasks it
starts. All cores can share a `Net.TcpListener`, so a server that uses the whole
computer is one more line: `par for _ in 0..Task.cores`, and `await serve listener`
in it.

Threads can change a value in a `Mutex` together. `lock` waits until no other thread
has it, and `value` is what is in it. The lock is free again at the end of the
statement, or when the variable it is in goes out of scope. That variable needs a `mut` only
where `value` changes, so `let all = counts.lock` is enough to read it:

```fsharp
let main () =
  let words = ["tea", "lamp", "tea", "oak", "tea"]
  let counts: Mutex<Map<String, u32>> = Mutex.new Map.new
  par for word in words
    _ = await Time.sleep (millis 1)
    let mut all = counts.lock
    all.value[word.clone] += 1
  let all = counts.lock
  print "#{all.value.get "tea":?} of #{all.value.values.sum}"
```

```text
Some 3 of 5
```

- A lock can't be held during an `await`. For a number or a `bool`, an `Atomic` is
  simpler and faster.
- Sockets, futures and a `Channel` stay on the thread that made them. The tasks around
  a `par for` go on when it has ended.

A `CoreChannel` hands work from core to core. It has all that a `Channel` has, and tasks on
any thread can send to it and receive from it. Here one core makes the jobs, and all of them
work:

```fsharp
let async make (jobs: &CoreChannel<u64>) =
  for n in 1..=1000
    _ = await jobs.send n
  jobs.close

let async work (jobs: &CoreChannel<u64>) (sum: &Atomic<u64>) =
  while true
    let Ok n = await jobs.recv else break
    _ = sum.fetch_add (n * n) .Relaxed

let main () =
  let jobs: CoreChannel<u64> = CoreChannel.new 100
  let sum: Atomic<u64> = Atomic.new 0
  par for core in 0..Task.cores
    await Task.scope fun tasks ->
      if core == 0 then tasks.spawn (make jobs)
      tasks.spawn (work jobs sum)
  print (sum.load .Relaxed)
```

```text
333833500
```

- **Give no round only one side.** A thread does one round to its end before it takes the next,
  and there are at most as many threads as cores. With `par for side in 0..2`, a computer with
  one core would first only send, and never receive. With `Task.cores` rounds, each has a thread.
- If every thread waits for a `CoreChannel`, the program stops and says so, as when nobody calls
  `close`. A program with Rust crates, or a crate for Rust, waits on: nobody knows there what
  Rust's threads do.
- What goes through it must be able to go to another thread. A socket can't, and a borrow can
  if it lasts as long as the channel.
- Tasks on one thread are faster with a `Channel`.

## Files, Modules and Crates

A file is either a script, with statements at the top level, or it has a `main`.
The arguments of `main` come from the command line: `let main path ~(top = 3)`
runs as `nozomi run words.nz notes.txt --top 5`. Without its flag, `~(file: String?)`
is `None`, and a `bool` with the default `false` is `false`. For a list, write
`let main (args: Vector<String>) = …`. `main` can't give back a function. A
file that starts with the line `#!/usr/bin/env nozomi` can be started by its name,
after `chmod +x`. That name needs no `.nz`.

`--help` shows the arguments, with the docs of `main` and of each parameter:

```fsharp --help
/// Greets someone.
let main
  /// Who to greet.
  (name: String)
  /// How often.
  ~(times: u32 = 1) =
    for _ in 0..times
      print "Hello, #{name}!"
```

```text
Greets someone.

usage: main NAME [--times VALUE]

  NAME           Who to greet.
  --times VALUE  How often. [default: 1]
```

A program ends with code 0, or with 1 if `main` gives an error. With `: u8` behind its
parameters, `main` gives the code itself, and with `: Result<u8, Error>` in an `Ok`. Without
that type, a last value that is a `u8` is no code. `Process.exit` ends the program from
anywhere, with what was printed so far:

```fsharp
/// As `grep` does it: 1 if there is nothing, and 2 if something went wrong.
let main ~(word: String = "tea") ~(path: String = "notes.txt") : u8 =
  let text = match Fs.read path with
    | Ok text -> text
    | Err why ->
      eprint why
      Process.exit 2

  let found = text.lines.filter (_.contains word) |> .count
  print "#{found} lines"
  if found == 0 then 1 else 0
```

```text
notes.txt: No such file or directory (os error 2)
```

After `Process.exit` no `drop` runs, so `flush` a file of `Fs.create` before it.

What is typed or piped in comes from `Io`: `Io.read_all` gives all of it as text, and
`Io.read_line` the next line. `Io.write_bytes` writes bytes that aren't text, without a
line break.

```fsharp
use Nozomi.SortedMap

let main () =
  let mut totals: SortedMap<String, i64> = SortedMap.new
  for line in Io.read_all.lines
    let parts = line.words
    continue if parts.len != 2
    let Ok amount: Result<i64, _> = parts[1].parse else continue
    totals[parts[0]] += amount
  for (name, total) in totals
    print "#{name} #{total}"
```

With the lines `tea 3`, `lamp 5` and `tea 4` it prints:

```text
lamp 5
tea 7
```

A module is a file in the same folder. This one is `shapes.nz`:

```fsharp shapes.nz
let double (n: u32) = n * 2

struct Square
  side: u32
```

The program names it with `mod`, and can `use` what is in it:

```fsharp
mod Shapes

use Crate.Shapes.Square

let main () =
  let square = Square { side: 4 }
  print (Shapes.double square.side)
```

```text
8
```

The modules of a module are in a folder with its name, and it has the `mod` lines for
them:

```text
main.nz            mod Lib
lib.nz             mod Copy
lib/copy.nz        let twice text = …
```

That is `Lib.Copy.twice` in `main.nz`. `Crate` begins at the main file, so
`use Crate.Lib.Copy` works in every file, and then `Copy.twice` does.

One `use` line can take several names, or all of them:

```text
use Crate.Shapes.{Square, double}
use Crate.Shapes.*
```

A name that the file declares, or uses by itself, comes before one from a `*`. If
two places have the name, the compiler asks which one you mean where you use it.
This includes the language's own names. If `use Crate.Tools.*` brings a `drop`,
write `use Crate.Tools.drop` for that one or `use Nozomi.drop` for the language's.
Likewise, `use Nozomi.Result` keeps the ordinary `Result` when a Rust crate has
one too.

Everything in it is public, unless there is a `shapes.nzi` with the public
types: `val double : u32 -> u32`, and `struct Square` to hide its fields.
`nozomi interface shapes.nz` prints a draft of it: remove what is private, and
write a type for each `_`. A listed method borrows all of `self`, unless its line
names the fields: `val note : &mut self { log } -> String -> ()`.

`Set`, `Json`, `Math`, `Random`, `Time`, `Channel`, `CoreChannel`, `Mutex`, `Net`,
`Fs`, `Path`, `Env`, `Process` and `Io` need no `use`. `SortedMap`, `Deque`, `Heap`, `List`, `Pool`, `Texts`, `Block`, `Test` and `Verify` do: `use Nozomi.Heap`. A [package](packages.md) is used as
`use Http` or `use Http.read`. For a Rust
crate, list it under `[rust]` in `package.toml`, and write `use Rust.regex.Regex`. Rust's own library
is there without that, as in `use Rust.std.time.Instant`. A Rust type can have
a number in it: `Matrix<f64, 2, 3>`. Call a function through the name that says the
most, `Matrix3.identity`, or annotate the result, so that all of its type is known.

A C library needs a block that lists what the file uses of it. A call is `unsafe`, so write a
function around it:

```nozomi
use Nozomi.C

extern "c" as LibC
  val strlen : *const u8 -> usize

let length (text: &String) : Result<usize, String> =
  let in_c = try C.Text.from text
  // SAFETY: `in_c` ends in 0, and is there during the call.
  Ok (unsafe LibC.strlen in_c.start)

let main () = print (try length "nozomi")
```

```text
6
```

The types are numbers, `bool`, pointers, and structs of the block, which have the layout of C. One
that only C looks into needs no fields: `struct sqlite3` is a line of the block, and `*mut sqlite3`
its type. The module `C` turns texts and Vectors into pointers, and back. A parameter can be a
function that C calls, `(*mut () -> i32)`, but it can't use a variable from outside. `ignorable val`
is for a result that a call may leave unused. Any library but `c` and `m` needs a line under `[c]`
in `package.toml`: `sqlite3 = "3.40"` if `pkg-config` knows it, or
`mine = { lib = "mine", path = "lib" }`. The other way around,
`nozomi build --c pricing.nz -o pricing` makes a library with a header of what `pricing.nzi` lists.

A Rust derive is written by its path, with no `use`:
`struct User deriving Rust.serde.Serialize, Rust.serde.Deserialize`. Then
`Rust.serde_json.to_string` and `from_str` work with a `User`. Its fields can be numbers, text, Vectors, Maps,
Options, tuples, and types with the same derive, but no borrows. Rust gets a copy
of the value with its own types in it, and a `HashMap` for a Map, so the order of
a Map is lost there. The functions of the derived trait are there too: `Args.parse`
for `deriving Rust.clap.Parser`. The attributes of a derive go on lines of their own
above the type, a field or a variant, as in Rust: `#[serde(rename_all = "camelCase")]`,
`#[arg(short, long)]`. They can't name a Nozomi function. Rust macros can't be used, and
[there is another way for the common ones](rust-crates.md#instead-of-a-macro).

## Tests

A test is a function with `#[test]` above it, next to the code it is about. It
fails when an `assert` isn't true, when anything else stops it, or when it gives
an `Err`:

```fsharp
let half (n: u32) =
  fail "#{n} is odd" if n % 2 == 1
  Ok (n / 2)

#[test]
let halves_even_numbers () =
  assert try half 8 == 4
  assert half 7 == Err "7 is odd"

let main () = print (try half 10)
```

```text
5
```

`assert` works in any code, also in a program that was built, and shows both
sides of a comparison. It takes all that follows it as the condition, so
`assert a == b` needs no parentheses:

```text
error: this isn't true: `try half 8 == 5`
  left:  4
  right: 5
```

`nozomi test` runs all tests of the programs in this folder. `nozomi test
order.nz` takes one file, and `nozomi test half` those with `half` in their name.
They run at the same time, so two tests shouldn't write the same file. A test can
be `async`.

`Test.check` runs a function with 100 made-up inputs. Values of your own types come
from a function that takes the `&mut Gen`:

```fsharp
use Nozomi.Test

struct Item
  price: u32
  is_sold: bool

let item (gen: &mut Gen) = Item { price: gen.u32, is_sold: gen.bool }

let unsold (items: &Vector<Item>) : Vector<&Item> =
  items.filter (fun i -> !i.is_sold)

#[test]
let unsold_leaves_items_out () =
  Test.check fun gen ->
    let items = gen.vector (fun g -> item &mut g)
    assert (unsold items).len <= items.len

let main () = print (unsold [Item { price: 5, is_sold: false }]).len
```

```text
1
```

If the function stops, `nozomi test` looks for a smaller input that stops it too, shows
that one, and a number that makes the same inputs again: `nozomi test --seed 2751`.

`Test.record value "expected"` compares a text with what is written in the source (use
`"#{x:?}"` for other values). When it changes, `nozomi test` shows the lines that differ,
and `nozomi test --promote` writes the new text back into the file. Start with `""`.

An example in a comment above a function or a type runs as a test too. It is
indented by four spaces more than the comment:

```text
/// Adds up prices.
///
///     assert total [1, 2] == 3
val total : &Vector<u32> -> u32
```

## Every State of a Model

Some bugs need an unlucky order of events: two threads and a lock, a queue that is full, a
message that is lost. `Verify` tries every order. Describe what you want to check as a
small model: a type for its state, an enum for what can happen, and a function that says
what an action makes of a state, or `None` if it can't happen then. A rule has a name, and
a function that is true if all is well.

The doors of this airlock must never both be open:

```fsharp
use Nozomi.Verify

struct Airlock deriving Clone, Eq, Hash
  inner_open: bool
  outer_open: bool

enum Action
  | OpenInner
  | CloseInner
  | OpenOuter
  | CloseOuter

let step (now: &Airlock) (action: &Action) =
  let mut next = now.clone
  match action with
    | .OpenInner when !now.outer_open -> next.inner_open = true
    | .CloseInner -> next.inner_open = false
    | .OpenOuter -> next.outer_open = true
    | .CloseOuter -> next.outer_open = false
    | _ -> return None
  Some next

let check () =
  Verify.check Airlock { inner_open: false, outer_open: false }
    ~actions:[.OpenInner, .CloseInner, .OpenOuter, .CloseOuter]
    ~step
    ~rules:[("one door stays shut", fun now -> !(now.inner_open && now.outer_open))]

#[test]
let one_door_stays_shut () =
  let proved = try check
  assert proved.states == 3

let main () =
  let Err problem = check else return
  print problem
```

```text
the rule "one door stays shut" is broken after 2 steps:
  start      Airlock { inner_open: false, outer_open: false }
  OpenInner  Airlock { inner_open: true, outer_open: false }
  OpenOuter  Airlock { inner_open: true, outer_open: true }
```

`nozomi test` shows the same for the test. No shorter way breaks a rule. The outer door
opens without a look at the inner one: with `| .OpenOuter when !now.inner_open -> …` the
test passes.

- **What "proved" means:** the rules hold in every state that this model can reach from
  its start. It is about the model, and not about the real program: what you left out of
  the model isn't checked.
- The number of `states` shows that the model does something. If it is smaller than you
  expect, some action can never happen.
- A state in which no action is possible is a deadlock, and a problem too. Say where it is
  fine to stop: `~can_stop:(fun now -> now.is_done)`.
- A model that never ends gives the error "not finished", and never "proved". The search
  stops at 100,000 states, or earlier if they take a lot of memory, as when a list in them
  only grows. `~limit:1_000_000` comes last and allows more.
- Keep a model small: two threads and three places in a queue find most mistakes.

`nozomi guide Verify` shows the rest, and
[`examples/payments.nz`](../examples/payments.nz) is a longer one.

## Library

Arguments follow the name. `T?` is an `Option<T>`. Write `&mut Option<T>` to
borrow an Option and `&mut T?` for an optional borrow. An optional function is
`(A -> B)?`, and an optional future is `(async T)?`. A method that changes its
value is marked with `!`, which isn't part of its name.

| Type | What it has |
| --- | --- |
| `String` | `String.from_utf8 bytes` (an Option), `len` (bytes), `is_empty`, `trim`, `trim_start`, `trim_end`, `trim_where f` (characters at both ends that pass), `lower`, `upper`, `chars`, `bytes`, `words`, `lines`, `split sep`, `split_where f` (at the characters that pass), `split_once sep`, `rsplit_once sep`, `contains s`, `find s` (a place), `find_from place s`, `rfind s` (the last place), `get (0..place)`, `starts_with s`, `ends_with s`, `eq_ignore_case s` (letters from A to Z in either case), `strip_prefix s`, `strip_suffix s`, `replace old new`, `repeat n`, `parse`, `parse_base 16`, `push c`!, `push_str s`!, `pop`!, `insert byte_place c`!, `remove byte_place`! (returns the character), `clear`!. Insert accepts the end of the text; remove requires a character there. Both require a UTF-8 character boundary. `String.with_capacity n` has memory for so many bytes. The `sep` or `s` that a method looks for can be a `char` too: `vowels.contains c`. A written one is a text, as in `text.split ","` |
| `Vector<T>` | `len`, `is_empty`, `first`, `last`, `last_mut`! (an Option of the item, to change it), `get i`, `xs[2..5]`, `xs[2..]`, `xs[..5]`, `contains x`, `push x`!, `pop`!, `insert i x`!, `remove i`!, `swap_remove i`!, `swap i j`!, `extend ys`!, `clear`!, `fill x`!, `truncate n`!, `split_off n`!, `retain f`!, `dedup`!, `pushed x` and `replaced i x` (they [give it back](#giving-a-collection-back)), `sort`!, `sort_by key`!, `sort_with order`!, `par_sort`!, `par_sort_by key`!, `par_sort_with order`!, `reverse`!, `sorted`, `is_sorted`, `binary_search x` (the place of `x` in an ordered Vector, or where it belongs), `reversed`, `map f`, `filter f`, `filter_map f`, `flat_map f`, `flatten` (on a Vector of Vectors or of Options), `chain other`, `inspect f`, `scan start f` ([a state that goes along](#a-chain-with-a-state)), `fold start f`, `reduce f` (with the first item as the start, as an Option), `unzip` (pairs into two Vectors), `any f`, `all f`, `find f`, `position f`, `sum`, `product`, `min`, `max`, `min_by key`, `max_by key`, `min_with order`, `max_with order`, `top n`, `top_by n key`, `take n`, `skip n`, `take_while f`, `skip_while f`, `zip ys`, `enumerate`, `chunks n`, `windows n`, `chunk_by same`, `step_by n`, `lazy`, `partition f`, `group_by key`, `to_set`, `join sep`, and for a Vector of Results `all_ok` (their values, or the first error) and of Options `all_some` (their values, or `None`) |
| `Map<K, V>` | `len`, `is_empty`, `get k`, `get_mut k`! (an Option of the value, to change it), `contains_key k`, `insert k v`!, `remove k`!, `keys`, `values`, `to_vector`, `top n`, `retain f`!, `clear`!, and `inserted k v`, `removed k` and `updated k f`, which [give it back](#giving-a-collection-back). It keeps the order in which things were added, and `==` ignores it. A key needs `Eq` and `Hash`, so an own type derives them |
| `SortedMap<K, V>` | Needs `use Nozomi.SortedMap`. What a Map has up to `to_vector` and its `m[k]`, `inserted`, `removed` and `updated`, and `first`, `last`, `pop_first`!, `pop_last`!, `before k`, `after k`, `starting k`, `between k l`. It keeps its keys in order |
| `Set<T>` | `from xs` (it takes the items, and `xs.to_set` lends them), `len`, `contains x`, `insert x`!, `remove x`!, `inserted x` and `removed x` (they [give it back](#giving-a-collection-back)), `union s`, `intersection s`, `difference s`, `is_subset s`, `to_vector`, and `==` in any order |
| `Range<T>` | `start`, `end` (the one after the last), and what a Vector has that doesn't change it, as in `(0..n).reversed`. As an argument it needs parentheses: `text.get (2..5)` |
| `Deque<T>` | Needs `use Nozomi.Deque`. A queue with two ends: `new`, `len`, `is_empty`, `push_front x`!, `push_back x`!, `pop_front`!, `pop_back`!, `iter` |
| `Pool<T>` | Needs `use Nozomi.Pool`. `Pool.new`, `nodes.add item`! gives an `Id<T>`, `nodes.len`, `nodes[id]` for reading or changing, `for node in nodes` in insertion order, and `for id in nodes.ids` to change them in the loop. Use an id only with its own pool. Both `Id<T>` and `Id<T>?` take four bytes |
| `Texts` | Needs `use Nozomi.Texts`. Many short texts in one block. `Texts.new`, `words.push text`!, `words.len`, `words[i]`, `for word in words` in insertion order. A read borrows the list. Use `words[i].clone` to keep a copy across a push |
| `Heap<T>` | Needs `use Nozomi.Heap`. A priority queue: `new`, `len`, `is_empty`, `push x`!, `pop`! (the largest first) |
| `Block<T>` | Needs `use Nozomi.Block`. Raw memory that the library's own types are made of, mostly `unsafe` (`nozomi guide Block`). Prefer a Vector |
| `C` | Needs `use Nozomi.C`. What the functions of a C library take and give: `C.Text.from s`, `C.read_text p`, `C.start xs`, `C.list p count` ([Using C libraries](c-libraries.md)) |
| `List<T>` | Needs `use Nozomi.List`. A linked list: `from xs`, `len`, `is_empty`, `first`, `last`, `push_front x`!, `push_back x`!, `pop_front`!, `pop_back`!, `append list`!, and `cursor`! to change it in the middle (`nozomi guide List`). Prefer a Vector |
| `Option<T>` | `is_some`, `is_none`, `unwrap`, `unwrap_or x`, `unwrap_or_else f`, `expect why`, `map f`, `filter f`, `zip other`, `and_then f`, `or other`, `ok_or error`, `take`! (leaves `None`); for `T??` `flatten`, and for `Result<T, E>?` `transpose` |
| `Result<T, E>` | `is_ok`, `is_err`, `unwrap`, `unwrap_or x`, `unwrap_or_else f` (`f` gets the error), `expect why`, `map f`, `and_then f`, `map_err f`, `or other`, `ok` (an Option); for `Result<Result<T, E>, E>` `flatten`, and for `Result<T?, E>` `transpose` |
| Whole numbers | `abs`, `pow n`, `isqrt` (the square root, rounded down), `min n`, `max n`, `clamp lo hi`, `checked_add n`, `checked_sub n`, `checked_mul n` (an `Option`), `saturating_add n`, `saturating_sub n`, `saturating_mul n`, and for `u8` to `u64` and `usize` `div_ceil n` (rounded up), `is_power_of_two`, `next_power_of_two`, `u32.from x` (always fits), `u8.try_from x` (a Result), `u8.truncate_from x`, `u32.MAX`, `+%` wraps around. For bits `count_ones`, `leading_zeros`, `trailing_zeros`, `rotate_left n`, `rotate_right n`. For bytes `to_le_bytes` and `to_be_bytes` (a `Vector<u8>`), and `u16.from_be_bytes bytes[0..2]` and `from_le_bytes`, which need as many as the type has |
| Floats | `sqrt`, `abs`, `floor`, `ceil`, `round`, `trunc`, `fract`, `min x`, `max x`, `clamp lo hi`, `pow x`, `exp`, `ln`, `log2`, `log10`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `y.atan2 x`, `x.mul_add a b` (`x * a + b`, rounded once), `is_nan`, `is_infinite`, `is_finite`, `ieee_eq x`, `total_cmp x`, `f64.from n`, `f64.PI`, `f64.MAX`, `f64.MIN` and `f64.INFINITY`. A number in the program that is too large for its type, such as `1e300` as an `f32`, is an error. `==` compares two of them as the processor does: a NaN equals nothing, and `-0.0 == 0.0`. It gives a warning, since floats are rarely exactly equal after a calculation: `(a - b).abs < 0.001` allows a small difference, and `a.ieee_eq b` is the same as `==`, without the warning. They have no `Eq`, so a value with a float in it has no `==`, and a float is no key of a Map. They have no `Ord`: `xs.sort_with f64.total_cmp`. It puts a NaN first or last, by its sign, which depends on the processor for a result such as `0.0 / 0.0`. Take NaNs out first (`.filter (fun x -> !x.is_nan)`) if the order has to be the same everywhere |
| `char` | `is_digit`, `is_alphabetic`, `is_alphanumeric`, `is_whitespace`, `is_uppercase`, `is_lowercase`, `is_punctuation`, `to_digit`, `lower`, `upper` |
| `Verify` | Needs `use Nozomi.Verify`. `Verify.check` tries every state of a model, and gives `Proved` with its `states`, or a `Problem`: [Every State of a Model](#every-state-of-a-model) |
| `Test` | Needs `use Nozomi.Test`. `Test.check fun gen -> …` for a [`#[test]`](#tests), with `~cases:1000` before the `fun` for more inputs. `gen` makes a `bool`, `i32`, `u32`, `i64`, `u64`, `f64`, `char` or `string`, `below n`, `vector (fun g -> g.i32)` and `choose ["up", "down"]`. `Test.record value "expected"` checks a recorded text, and `nozomi test --promote` updates it |
| `Time` | `secs n`, `millis n`, `micros n` and `nanos n` make a Duration (`as_secs`, `as_millis`, `as_micros`, `as_nanos`), with `+`, `-` and an order: `start.elapsed > secs 1 + millis 500`. `Duration.default` is zero, and a Map can have them as keys. `time * 2` and `time / 2` take a whole number of any type, and a result below zero or of more than 584 years stops the program. `#{time}` and `#{time:?}` show it as `1.50s`. `Time.now` gives an Instant for measuring: `start.elapsed`, or `later - earlier`, `Time.unix_secs` and `Time.unix_millis` the time since 1970 for logs, and `await Time.sleep d` waits |
| `Io` | `Io.read_all`, `Io.read_line` (an Option), `Io.write_bytes bytes` |
| `Fs` | `read path`, `write path text`, `read_bytes path`, `write_bytes path bytes`, `append path text`, `append_bytes path bytes`, `open path` (a File, for `file.read text`! and `file.read_bytes bytes`! in parts, [below](#large-files)), `create path` (a Writer, for `file.write text`!, `file.write_bytes bytes`! and `file.flush`!), `metadata path` (`size`, `is_file`, `is_dir`, `is_link` and `modified`), `read_dir path` (a sorted Vector of entries with `name`, `path`, `is_file`, `is_dir` and `is_link`), `mkdir_all path`, `remove path` (never a full folder), `remove_all path` (a folder with everything in it), `rename from to`, `copy from to`: all give a Result. `exists path`, `is_file path` and `is_dir path` give a bool |
| `Path` | A path is a String. `is_absolute path`, `components path`, `join folder name`, `parent path`, `file_name path`, `stem path`, `extension path` (Options), `canonicalize path` (a Result) |
| `Json` | `try Json.parse text` gives a `Json.Value`, which is a `.Null`, `.Bool`, `.Number`, `.Text`, `.List` or `.Object`. `value.get "name"` is what an object has there, as an Option, and `value.to_text` writes it. For types of your own, use [`serde_json`](rust-crates.md#json-the-command-line-and-errors) |
| `Random` | `Random.below 6` (from 0 to 5), `Random.float` (from 0 to 1), and `let mut rng = Random.rng`, or `Random.Rng.seeded 7` for the same numbers each time, with `below n`!, `float`!, `pick xs`! (an Option) and `shuffle &mut xs`! |
| `Math` | `gcd a b`, `lcm a b` and `lerp from to part` |
| `Env` | `get name` (an Option), `vars` (a Map), `args`, `current_dir` and `set_current_dir path` (Results) |
| `Process` | `try Process.read "git" ["log", "-1"]` is the text it prints, and an error if it fails. `Process.run` takes the same, and gives `code`, `is_ok`, `stdout` and `stderr`. Both can take `~dir:folder`, `~env:[("LANG", "C")]` and `~input:text`, in this order. `Process.run_bytes` has bytes in place of the texts. `Process.start` takes the same as `run` and doesn't wait: `try await server.read_line` is an Option of the next line, `server.wait` gives what `run` gives, and `server.kill` ends it, as the end of its scope does. There is no shell. `Process.exit 2` ends this program with a code, [anywhere](#files-modules-and-crates). `await Process.asked_to_stop` waits for Ctrl-C or the signal of `kill`, so that a program can finish something first |

`nozomi guide Map` shows all of this for one type or module, with its docs.

## Habits That Give Errors

What you may know from another language, and what it is here. `nozomi fix` makes many of these
edits for you.

| Not | But |
| --- | --- |
| `fn f(x: u32) -> u32 { … }` | `let f (x: u32) : u32 = …` |
| `f(a, b)`, `xs.len()` | `f a b`, `xs.len` |
| `f a.g b` for `f (a.g b)` | write the parentheses |
| `text.find "a" ?? 0`, `x?` | `text.find "a" \|> .unwrap_or 0`, `try x` |
| `println!("{x}")`, `format!("{x}")` | `print "#{x}"`, `"#{x}"` |
| `text.parse::<u32>()`, `Pair<u8>.new` | `let n: Result<u32, _> = text.parse`: the type goes where the value does |
| `a + b` for text | `"#{a}#{b}"`, or `text.push_str b` |
| `let sorted = xs.sort` | `let sorted = xs.sorted`: `sort` changes `xs`, and gives nothing |
| `vec![1, 2]`, `HashMap::new()` | `[1, 2]`, `Map.new` |
| `pub`, `export`, `public` | nothing: other files can use what a file has, and an `.nzi` file says less |
| `static LIMIT: u32 = 3;`, `#define LIMIT 3` | `const LIMIT: u32 = 3`, `const LIMIT = 3` |
| `#include <stdio.h>`, `import math` | nothing: the standard library is there |
| `Shape::Circle(r) => …` | `\| .Circle r -> …` |
| `\|x\| x + 1` | `fun x -> x + 1` or `_ + 1` |
| `next` to skip a round | `continue` |
| a variable called `then`, `with`, `type` or `continue` | another name: these are words of the language |
| `if x > 3 { … }`, `match x { … }` | `if x > 3 then`, `match x with`, and a block |
| `switch (x) { case 1: case 2: … default: … }` | `match x with`, and arms such as `\| 1 \| 2 -> …` and `\| _ -> …` |
| `while let Some x = f` | `while true`, and `let Some x = f else break` in it |
| `total = 0 if late` | `if late then total = 0` |
| `a if x > 3 else b`, `x > 3 ? a : b` | `if x > 3 then a else b` |
| `\| Some n if n > 9 -> …` | `\| Some n when n > 9 -> …` |
| `x as u64` | `u64.from x` |
| `&'a str`, `*x += 1` | `&String`, `x += 1` |
| `let _ = f x` | `_ = f x` |
| `let name &self` in a struct with a field `name` | another name: `cat.name` could be either |
| `#[derive(Clone)]` | `struct Order deriving Clone` |
| `let rec f x = …`, `let x = 1 in …` | `let f x = …`, and a new line |
| `begin … end`, `x :: rest`, `fst p` | indentation, a loop, `p.0` |
| `a & b`, `a \| b` on numbers | `a && b`, `a \|\| b` |
| `a <> b`, `not x` | `a != b`, `!x` |
| `loop { … }` | `while true` |
| `do { … } while (x > 3);` | `while true`, and `break if !(x > 3)` as its last line |
| `assert_eq a b` | `assert a == b` |
| `f !x`, `f a -1`, `Some *x` | `f (!x)`, `f a (-1)`, `Some (*x)` |
| `Entry { size, ..old }` | `{ old with size }` |
| `panic!("why")`, `todo!()`, `exit(1)` | `x.expect "why"` or `fail "why"`, `...`, `Process.exit 1` |
| `load(x).await?` | `try await load x` |
| `for i in range(10):`, `enumerate(xs)` | `for i in 0u32..10`, `xs.enumerate` |
| `len(xs)`, `max(xs)`, `sorted(xs)`, `str(x)` | `xs.len`, `xs.max` (an Option), `xs.sorted`, `"#{x}"` |
| `for (i = 0; i < n; i++)`, `for i, x := range xs` | `for i in 0..n`, `for (i, x) in xs.enumerate` |
| `n, err := parse x`, `n, ok := ages[name]` | `let n = try parse x`, `if let Some n = ages.get name then` |
| `let x, y = point`, `return a, b` | `let (x, y) = point`, `return (a, b)` |
| `null`, `x is None`, `x === undefined` | `None`, `x.is_none` |
| `String \| null`, `name?: string` | `String?`, `name: String?` |
| `if (x !== null) { … }` | `if let Some x = x then`, and in the block `x` is what is in it |
| `low === null \|\| x < low` | `low.is_none \|\| x < low.unwrap`: a question doesn't change what `low` is |
| `print("a", b)`, `print x + 1` | `print "a #{b}"`, `print (x + 1)` |
| `console.log(a, b)`, `printf("%d\n", n)` | `print "#{a} #{b}"`, `print "#{n}"` |
| `x: int = 5` | `let x: i64 = 5` |
| `int x = 5;`, `var x int = 5` | `let x: i64 = 5`, with `mut` if it changes later |
| `int xs[3] = {1, 2, 3};`, `char name[20];` | `let xs: Vector<i64> = [1, 2, 3]`, `name: String` |
| `int *p = &x;` | `let p = &x` lends it, `let p = &mut x` lends it to change: only `unsafe` code has pointers |
| `total = 0` for a new name | `let total = 0`, or `let mut total = 0` if it changes later |
| `list[int]`, `number[]`, `-> int:` | `Vector<i64>`, `Vector<f64>`, `: i64 =` |
| `make([]int, 0)`, `make(map[string]int)` | `let xs: Vector<i64> = []`, `let ages: Map<String, i64> = Map.new` |
| `xs = append(xs, x)`, `xs[1:3]` | `xs.push x`, `xs[1..3]` |
| `func(int) int`, `impl Fn(i64) -> i64`, `(x: number) => string` as a type | `i64 -> i64`, `f64 -> String` |
| `typedef int id;`, `typedef struct { … } point;` | `type id = i64`, `struct point` |
| `const best = cheapest(items);` in a function | `let best = cheapest items`: a `const` is known before the program runs |
| `const add = (a: i64, b: i64) => a + b;` | `let add (a: i64) (b: i64) = a + b` |
| `xs.map(x => x * 2)`, `[x * 2 for x in xs]` | `xs.map fun x -> x * 2` |
| `if x = 5`, `a and b`, `a or b`, `x in xs` | `if x == 5 then`, `a && b`, `a \|\| b`, `xs.contains x` |
| `interface Dog { name: string; }`, `type Dog struct { … }` | `struct Dog`, and a line `name: String` below it |
| `new Dog("Rex")` | `Dog { name: "Rex" }` |
| `raise ValueError("why")`, `throw` | `fail "why"` in a function that gives a `Result` |
| `with open(path) as file` | `try Fs.read path` |
| `x.iter().map(f).collect()` | `x.map f` |

