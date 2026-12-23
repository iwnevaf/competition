import competition
import std/strutils

proc solve(sc: Scanner) =
  let divs = sc.nextInt.divisors
  echo divs.len
  echo divs.join(" ")

solve(initScanner(stdin.readAll))
