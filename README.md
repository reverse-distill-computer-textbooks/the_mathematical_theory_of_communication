# The Mathematical Theory of Communication: Study companion

Original notes for Claude E. Shannon and Warren Weaver’s 1949 University of Illinois Press volume (LCCN 49011922). It prints Weaver first, then Shannon. The guide follows Weaver’s three divisions and 11 numbered subsections, then Shannon’s introduction, five parts, §§1–29, and seven appendices. The 1948 journal installments are not the whole book.

- [Start here](start.md), or open [the Markdown chapters](chapters/).
- Run `python3 -m http.server 8000 --bind 127.0.0.1` and open `http://127.0.0.1:8000/` for the searchable reader. It loads pinned CDN assets; Markdown and code also work without them.

## Reproduce the labs

Use Python 3.10+ and a Rust compiler supporting the 2021 edition; no packages needed.

```sh
python3 -m unittest discover -s tests -v
for lab in interval_code repetition; do
  python3 "examples/$lab.py"
  rustc --edition=2021 "examples/$lab.rs" -o "/tmp/shannon-$lab"
  "/tmp/shannon-$lab"
  rustc -O --edition=2021 --test "examples/$lab.rs" -o "/tmp/shannon-$lab-test"
  "/tmp/shannon-$lab-test"
done
```

- [Compression versus decisions](chapters/lab-interval-code.md): checks 131,072 lossless round trips per language and contrasts compression with decision accuracy.
- [Repetition versus capacity](chapters/lab-repetition.md): checks 105 parameter pairs against all weighted noise paths for each short block.

## Edition sources and license

- [NLM edition record](https://www.ncbi.nlm.nih.gov/nlmcatalog/101639117) corroborates year and provenance; [the printed contents and body](https://studylib.net/doc/27005391/shannon-weaver-1949-mathematical) establish order and numbering. Weaver begins on p. 1 and Shannon on p. 29.
- [Weaver’s essay scan at UCSB](https://raley.english.ucsb.edu/wp-content/Engl800/Shannon-Weaver.pdf) and the [MIT-hosted corrected 1948 Shannon article](https://web.mit.edu/6.441/spring05/reading/shannon1948.pdf) supplement the volume.
- The MIT license covers only the original study companion. No textbook or exercise text or source figures are bundled.
