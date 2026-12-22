#!/usr/bin/env python3
"""Regression checks for format-rust.py's item-spacing prepass."""

import runpy
from pathlib import Path
import unittest

FORMAT = runpy.run_path(str(Path(__file__).with_name("format-rust.py")))
spacing = FORMAT["item_spacing"]


class ItemSpacingTests(unittest.TestCase):
    def test_imports_attributes_and_functions(self):
        source = (
            "use std::{path::PathBuf, time::Duration};\n"
            "use crate::Value;\n"
            "#[derive(Clone)]\n"
            "struct Example {}\n"
            "/// First.\n"
            "#[component]\n"
            "fn first() {}\n"
            "fn second() {}\n"
        )
        result = spacing(source)
        self.assertIn("Duration};\nuse crate", result)
        self.assertIn("use crate::Value;\n\n#[derive", result)
        self.assertIn("#[derive(Clone)]\nstruct", result)
        self.assertIn("struct Example {}\n\n/// First.", result)
        self.assertIn("/// First.\n#[component]\nfn first", result)
        self.assertIn("fn first() {}\n\nfn second", result)
        self.assertEqual(result, spacing(result))

    def test_methods_not_body_statements(self):
        source = (
            "impl Example {\n"
            "    fn first() {\n"
            "        let a = 1;\n"
            "        let b = 2;\n"
            "    }\n"
            "    #[inline]\n"
            "    fn second() {}\n"
            "}\n"
        )
        result = spacing(source)
        self.assertIn("let a = 1;\n        let b", result)
        self.assertIn("fn first() {\n        let a", result)
        self.assertIn("    }\n\n    #[inline]\n    fn second", result)

    def test_inline_modules_and_trait_items(self):
        source = "mod inner {\n    use super::*;\n    fn first() {}\n    fn second() {}\n}\ntrait Example {\n    fn first();\n    fn second();\n}\n"
        result = spacing(source)
        self.assertIn("use super::*;\n\n    fn first", result)
        self.assertIn("fn first() {}\n\n    fn second", result)
        self.assertIn("fn first();\n\n    fn second", result)

    def test_literal_and_comment_contents_are_preserved(self):
        source = 'fn first() {\n    let text = r##"\nfn fake() {}\nstruct Fake {}\n"##;\n    let brace = \'}\';\n    /* outer { /* inner } */ } */\n    let value = "{ }";\n}\nfn second() {}\n'
        result = spacing(source)
        self.assertIn('r##"\nfn fake() {}\nstruct Fake {}\n"##', result)
        self.assertIn("/* outer { /* inner } */ } */\n    let value", result)
        self.assertTrue(result.endswith("}\n\nfn second() {}\n"))

    def test_macro_bodies_are_not_treated_as_items(self):
        source = "macro_rules! make {\n    () => {\n        fn first() {}\n        fn second() {}\n    };\n}\nfn outside() {}\n"
        result = spacing(source)
        self.assertIn("fn first() {}\n        fn second() {}", result)
        self.assertTrue(result.endswith("}\n\nfn outside() {}\n"))


if __name__ == "__main__":
    unittest.main()
