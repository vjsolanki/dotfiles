return {
  {
    "williamboman/mason.nvim",
    opts = {
      ensure_installed = {
        -- TypeScript / JavaScript
        "typescript-language-server",
        "prettier",
        "eslint-lsp",

        -- Ruby / Rails
        "solargraph",
        "rubocop",

        -- Rust
        "rust-analyzer",

        -- SCSS / CSS
        "css-lsp",

        -- YAML
        "yaml-language-server",

        -- Lua (for neovim config)
        "lua-language-server",
        "stylua",
      },
    },
  },
}
