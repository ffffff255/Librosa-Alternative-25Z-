# Configuration file for the Sphinx documentation builder.
#
# For the full list of built-in configuration values, see the documentation:
# https://www.sphinx-doc.org/en/master/usage/configuration.html

# -- Project information -----------------------------------------------------
# https://www.sphinx-doc.org/en/master/usage/configuration.html#project-information
import os
from pathlib import Path
import sys

project = "librosa-alternative"
copyright = "2025-2026, Jakub Sikorski, Filip Fijałkowski"
author = "Jakub Sikorski, Filip Fijałkowski"

# -- General configuration ---------------------------------------------------
# https://www.sphinx-doc.org/en/master/usage/configuration.html#general-configuration

extensions = [
    "sphinx.ext.autodoc",
    "sphinx.ext.napoleon",  # Google/NumPy-style docstrings
    "sphinx.ext.autodoc",
]

# Napoleon configuration
napoleon_google_docstring = True
napoleon_numpy_docstring = False
napoleon_include_private_with_doc = False
napoleon_include_special_with_doc = False


templates_path = ["_templates"]
exclude_patterns = ["_build", "Thumbs.db", ".DS_Store"]


# -- Options for HTML output -------------------------------------------------
# https://www.sphinx-doc.org/en/master/usage/configuration.html#options-for-html-output

html_theme = "alabaster"
html_static_path = ["_static"]

# Alabaster theme options for wider content
html_theme_options = {
    "page_width": "1400px",
    "sidebar_width": "250px",
}


print(os.path.abspath(".."))
sys.path.insert(0, os.path.abspath("../.."))
# sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
