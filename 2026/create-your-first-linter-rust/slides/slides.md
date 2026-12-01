---
# try also 'default' to start simple
theme: seriph
# random image from a curated Unsplash collection by Anthony
# like them? see https://unsplash.com/collections/94734566/slidev
background: https://cover.sli.dev
# some information about your slides (markdown enabled)
title: Create Your First Linter in Rust
info: |
  ## Slidev Starter Template
  Create Your First Linter in Rust.

  Learn more at [Sli.dev](https://sli.dev)
# apply UnoCSS classes to the current slide
class: text-center
# https://sli.dev/features/drawing
drawings:
  persist: false
# slide transition: https://sli.dev/guide/animations.html#slide-transitions
transition: slide-left
# enable Comark Syntax: https://comark.dev/syntax/markdown
comark: true
# duration of the presentation
duration: 35min
---

# Create Your First Linter in Rust

From a Go developer

<div class="abs-br m-6 text-xl">
  <a href="https://github.com/manuelarte/talks/" target="_blank" class="slidev-icon-btn">
    <carbon:logo-github />
  </a>
</div>

<!--
The last comment block of each slide will be treated as slide notes. It will be visible and editable in Presenter Mode along with the slide. [Read more in the docs](https://sli.dev/guide/syntax.html#notes)
-->

---
layout: statement
hideInToc: true
---

# What is a linter?

<div v-click class="bg-gray-100 dark:bg-gray-800 p-8 rounded-xl text-2xl shadow-lg mt-8">
  Automatically analyze source code for potential errors, 
  stylistic issues, and <span v-mark.circle.red="2">violations of coding conventions</span>
</div>

---
layout: image-right
image: /qr-github-manuelarte.jpeg
backgroundSize: 20em 60%
hideInToc: true
---

# About Me

```rust [me.go] {2|all}
let me = TechLead {
    company: "🦁 ING".to_string(),
    name: "Manuel Doncel Martos".to_string(),
    skills: vec![
        vec!["☕ Java", "Spring Boot"],
        vec!["🦫 Go", "🐍 Python"],
        vec!["Kubernetes", "Docker"],
    ],
    interests: vec![
        "Open Source".to_string(),
        "Domain Driven Design".to_string(),
        "⚽ Football".to_string(),
    ],
};
```

---
layout: two-cols-header
transition: slide-down
hideInToc: true
---

# About Me

<br>

::left::

<img src="/gopher.png">

::right::

<img src="/ferris.svg">

---
layout: center
hideInToc: true
---

# Abstract Syntax Tree (AST)

---
transition: slide-up
layout: two-cols-header
hideInToc: true
---

# Go

::left::

```go
package main

import "fmt"

type User struct {
    Name    string
    Surname string
}

func main() {
	u := User{Name: "John", Surname: "Doe"}
	fmt.Printf("Hello, %+v!\n", u)
}
```

::right::

<v-click>

```plantuml
@startwbs
skinparam backgroundColor transparent
skinparam monochrome reverse
!option handwritten true

* ast.File
** ast.GenDecl
*** ast.ImportSpec
**** ast.BasicLit
** ast.GenDecl
*** ast.TypeSpec
*** ast.StructType
**** ast.Field
**** ast.Field
** ast.FuncDecl
*** ast.BlockStmt
**** ...
@endwbs
```

</v-click>

<style>
.two-cols-header {
  column-gap: 20px; /* Adjust the gap size as needed */
}
</style>

---
transition: slide-up
layout: two-cols-header
hideInToc: true
---

# Go Linter Example

Report distinct `const` declarations

::left::

```go
package main

// ✅
const foo = "foo"

// ❌
const john, doe = "john", 0 

// ❌
const (
    bob = "bob"
    alice = "alice"
)
```

::right::

```plantuml
@startwbs
skinparam backgroundColor transparent
skinparam monochrome reverse
!option handwritten true

* ast.File
** ast.GenDecl
*** ast.ValueSpec
**** ast.Ident
** ast.GenDecl
*** ast.ValueSpec
**** ast.Ident
**** ast.Ident
** ast.GenDecl
*** ast.ValueSpec
**** ast.Ident
*** ast.ValueSpec
**** ast.Ident

@endwbs
```

---
transition: slide-up
hideInToc: true
---

# Rust

<div class="grid">
  <div class="col-start-1 row-start-1" v-click v-click.hide="2">
    <img src="/star-trek-desperate.avif">
  </div>
  <div class="col-start-1 row-start-1" v-click="2">
    <ul>
      <li>AST</li>
      <li>Mid-Level Intermediate Representation (MIR)</li>
      <li>High-level Intermediate Representation (HIR)</li>
    </ul>
  </div>
</div>

---
layout: two-cols-header
---

# Rust

::left::

<div class="text-sm">

```rust
const FOO: &str = "foo";

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct User {
    name: String,
    surname: String,
}
```

</div>

::right::

<v-click>

```plantuml
@startwbs
skinparam backgroundColor transparent
skinparam monochrome reverse
!option handwritten true

* Crate
** Item
*** visibility: Inherited
*** kind: Const
**** ident: FOO#0
***** ident: str#0
***** Body: Lit("foo")

** Item
*** visibility: Public
*** kind: Struct
**** attributes: derive, allow
**** fields

@endwbs
```

</v-click>

---
layout: statement
---

# Create your first linter

---
hideInToc: true
---

# Steps:

- Identify if you need AST or HIR
- Declare test cases
- [Name your linter](https://rust-lang.github.io/rfcs/0344-conventions-galore.html#lints)
- Implement business logic
- Integrate it with [dylint](https://github.com/trailofbits/dylint)

---

# TODO

- Explain the linter we are going to build.
- Prepare the code to build it live.
- Explain clippy and dylint.

---
layout: center
class: text-center
---

# Learn More

[Documentation](https://sli.dev) · [GitHub](https://github.com/slidevjs/slidev) · [Showcases](https://sli.dev/resources/showcases)

<PoweredBySlidev mt-10 />
