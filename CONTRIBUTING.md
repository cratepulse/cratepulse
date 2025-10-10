# Contributing to libpulse SDKs

Thank you for your interest in contributing to libpulse! This document provides guidelines for contributing to any of our SDKs.

## 🎯 How Can I Contribute?

### Reporting Bugs

Before creating bug reports, please check existing issues. When creating a bug report, include:

- **Clear title and description**
- **Steps to reproduce**
- **Expected vs actual behavior**
- **SDK version and language runtime version**
- **Code samples** (if applicable)

### Suggesting Features

Feature requests are welcome! Please:

- **Check existing feature requests** first
- **Provide clear use cases**
- **Explain why this benefits users**
- **Consider which SDKs should support it**

### Contributing Code

1. **Fork the repository**
2. **Create a feature branch**: `git checkout -b feature/my-feature`
3. **Make your changes**
4. **Add tests** for new functionality
5. **Ensure all tests pass**
6. **Update documentation**
7. **Commit with clear messages**: `git commit -m "feat(rust): add custom metadata support"`
8. **Push and create a Pull Request**

## 📋 Development Setup

### Rust SDK
```bash
cd rust
cargo build
cargo test
cargo fmt -- --check
cargo clippy -- -D warnings
```

### Go SDK
```bash
cd go
go mod download
go test ./...
go fmt ./...
go vet ./...
```

### Node.js SDK
```bash
cd node
npm install
npm test
npm run lint
npm run build
```

### Python SDK
```bash
cd python
pip install -e ".[dev]"
pytest
black --check .
mypy .
```

## 📝 Commit Message Convention

We follow [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>(<scope>): <description>

[optional body]

[optional footer]
```

**Types:**
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

**Scopes:**
- `rust`, `go`, `node`, `python`: SDK-specific changes
- `docs`: Documentation changes
- `ci`: CI/CD changes
- `all`: Changes affecting all SDKs

**Examples:**
```
feat(rust): add span-based tracing support
fix(go): resolve connection timeout issue
docs(all): update authentication guide
chore(ci): add codecov integration
```

## 🧪 Testing Guidelines

- **Write tests** for all new features
- **Maintain test coverage** above 80%
- **Test edge cases** and error conditions
- **Use descriptive test names**
- **Mock external dependencies**

## 📖 Documentation Guidelines

- **Update README** for significant changes
- **Add inline documentation** for public APIs
- **Include code examples** for new features
- **Update CHANGELOG** following [Keep a Changelog](https://keepachangelog.com/)

## 🔄 Pull Request Process

1. **Ensure CI passes** on your branch
2. **Request review** from maintainers
3. **Address feedback** promptly
4. **Squash commits** if requested
5. **Wait for approval** from at least one maintainer

### PR Checklist

- [ ] Tests added/updated and passing
- [ ] Documentation updated
- [ ] CHANGELOG.md updated
- [ ] Commit messages follow convention
- [ ] Code follows language-specific style guides
- [ ] No breaking changes (or clearly documented)

## 🎨 Code Style

### Rust
- Follow [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- Use `rustfmt` for formatting
- Use `clippy` for linting

### Go
- Follow [Effective Go](https://golang.org/doc/effective_go)
- Use `gofmt` for formatting
- Use `golangci-lint` for linting

### Node.js
- Follow [Airbnb JavaScript Style Guide](https://github.com/airbnb/javascript)
- Use ESLint + Prettier
- TypeScript for type safety

### Python
- Follow [PEP 8](https://pep8.org/)
- Use `black` for formatting
- Use `mypy` for type checking

## 🏷️ Versioning

We use [Semantic Versioning](https://semver.org/):

- **MAJOR**: Breaking changes
- **MINOR**: New features (backward compatible)
- **PATCH**: Bug fixes

Each SDK maintains its own version number but tries to stay in sync for major versions.

## 📜 License

By contributing, you agree that your contributions will be licensed under the same license as the project (MIT or Apache-2.0).

## 💬 Questions?

- Open a [Discussion](https://github.com/libpulse/sdks/discussions)
- Join our community chat (link TBD)
- Email: maintainers@libpulse.dev

Thank you for contributing! 🎉