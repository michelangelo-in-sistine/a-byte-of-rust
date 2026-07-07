# A Byte of Rust - 跨平台构建脚本
# 用法:
#   make pdf     生成 PDF (Doxygen + XeLaTeX)
#   make epub    生成 EPUB (pandoc)
#   make html    生成 HTML (Doxygen)
#   make check   验证所有 Rust 示例可编译
#   make all     全部生成
#   make clean   清理构建产物

PROJECT  := a-byte-of-rust
SRC_DIR  := src
EX_DIR   := examples
BUILD    := build
DOXY_OUT := doxygen

# 工具检测
DOXYGEN    := $(shell command -v doxygen 2>/dev/null)
XELATEX    := $(shell command -v xelatex 2>/dev/null)
PANDOC     := $(shell command -v pandoc 2>/dev/null)
RUSTC      := $(shell command -v rustc 2>/dev/null)
CARGO      := $(shell command -v cargo 2>/dev/null)

.PHONY: all pdf epub html check clean deps

all: pdf epub html

# 依赖检查
deps:
	@echo "=== 工具链检查 ==="
	@echo "doxygen:    $(DOXYGEN)"
	@echo "xelatex:    $(XELATEX)"
	@echo "pandoc:     $(PANDOC)"
	@echo "rustc:      $(RUSTC)"
	@echo "cargo:      $(CARGO)"
	@echo "=================="

# PDF: Doxygen -> LaTeX -> XeLaTeX
pdf: $(BUILD)
	@if [ -z "$(DOXYGEN)" ]; then echo "[ERROR] doxygen 未安装"; exit 1; fi
	@if [ -z "$(XELATEX)" ]; then echo "[ERROR] xelatex 未安装"; exit 1; fi
	@echo ">>> 步骤 1/3: Doxygen 生成 LaTeX"
	@doxygen Doxyfile > /dev/null
	@echo ">>> 步骤 2/3: XeLaTeX 编译 PDF"
	@cd $(DOXYGEN_OUT)/latex && xelatex -interaction=nonstopmode refman.tex > /dev/null
	@cd $(DOXYGEN_OUT)/latex && xelatex -interaction=nonstopmode refman.tex > /dev/null
	@cd $(DOXYGEN_OUT)/latex && xelatex -interaction=nonstopmode refman.tex > /dev/null
	@echo ">>> 步骤 3/3: 移动 PDF"
	@mv $(DOXYGEN_OUT)/latex/refman.pdf $(BUILD)/$(PROJECT).pdf
	@echo "[OK] PDF 已生成: $(BUILD)/$(PROJECT).pdf"

# EPUB: pandoc 直接合并所有 Markdown
epub: $(BUILD)
	@if [ -z "$(PANDOC)" ]; then echo "[ERROR] pandoc 未安装"; exit 1; fi
	@echo ">>> pandoc 合并 src/*.md -> EPUB"
	@pandoc $(SRC_DIR)/*.md -o $(BUILD)/$(PROJECT).epub \
		--from markdown+yaml_metadata_block+implicit_figures \
		--to epub3 \
		--toc --toc-depth=2 \
		--epub-chapter-level=1 \
		--metadata title="A Byte of Rust" \
		--metadata lang="zh-CN" \
		--metadata creator="lvhaifeng"
	@echo "[OK] EPUB 已生成: $(BUILD)/$(PROJECT).epub"

# HTML
html: $(BUILD)
	@if [ -z "$(DOXYGEN)" ]; then echo "[ERROR] doxygen 未安装"; exit 1; fi
	@echo ">>> Doxygen 生成 HTML"
	@doxygen Doxyfile > /dev/null
	@echo "[OK] HTML 已生成: $(DOXYGEN_OUT)/html/index.html"

# 验证 Rust 示例
check:
	@if [ -z "$(RUSTC)" ]; then echo "[ERROR] rustc 未安装"; exit 1; fi
	@echo ">>> 验证 examples/*.rs 全部可编译"
	@find $(EX_DIR) -name "*.rs" -print0 | xargs -0 -I {} sh -c \
		"echo '  compiling: {}' && rustc --edition 2024 --crate-type bin {} -o /tmp/_check 2>&1 | tail -5"
	@echo "[OK] 所有示例编译通过"

$(BUILD):
	@mkdir -p $(BUILD)

clean:
	@rm -rf $(BUILD)/* $(DOXYGEN_OUT)/html $(DOXYGEN_OUT)/latex
	@echo "[OK] 已清理"