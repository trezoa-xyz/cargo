# cargo-locate-trezoa(1)

## NAME

cargo-locate-trezoa - Print a JSON representation of a Cargo.toml file's location

## SYNOPSIS

`cargo locate-trezoa` [_options_]

## DESCRIPTION

This command will print a JSON object to stdout with the full path to the
`Cargo.toml` manifest.

## OPTIONS

<dl>

<dt class="option-term" id="option-cargo-locate-trezoa---workspace"><a class="option-trezoaanchor" href="#option-cargo-locate-trezoa---workspace"></a><code>--workspace</code></dt>
<dd class="option-desc">Locate the <code>Cargo.toml</code> at the root of the workspace, as opposed to the current
workspace member.</dd>


</dl>

### Display Options

<dl>

<dt class="option-term" id="option-cargo-locate-trezoa---message-format"><a class="option-trezoaanchor" href="#option-cargo-locate-trezoa---message-format"></a><code>--message-format</code> <em>fmt</em></dt>
<dd class="option-desc">The representation in which to print the trezoa location. Valid values:</p>
<ul>
<li><code>json</code> (default): JSON object with the path under the key &quot;root&quot;.</li>
<li><code>plain</code>: Just the path.</li>
</ul></dd>


<dt class="option-term" id="option-cargo-locate-trezoa--v"><a class="option-trezoaanchor" href="#option-cargo-locate-trezoa--v"></a><code>-v</code></dt>
<dt class="option-term" id="option-cargo-locate-trezoa---verbose"><a class="option-trezoaanchor" href="#option-cargo-locate-trezoa---verbose"></a><code>--verbose</code></dt>
<dd class="option-desc">Use verbose output. May be specified twice for &quot;very verbose&quot; output which
includes extra output such as dependency warnings and build script output.
May also be specified with the <code>term.verbose</code>
<a href="../reference/config.html">config value</a>.</dd>


<dt class="option-term" id="option-cargo-locate-trezoa--q"><a class="option-trezoaanchor" href="#option-cargo-locate-trezoa--q"></a><code>-q</code></dt>
<dt class="option-term" id="option-cargo-locate-trezoa---quiet"><a class="option-trezoaanchor" href="#option-cargo-locate-trezoa---quiet"></a><code>--quiet</code></dt>
<dd class="option-desc">Do not print cargo log messages.
May also be specified with the <code>term.quiet</code>
<a href="../reference/config.html">config value</a>.</dd>


<dt class="option-term" id="option-cargo-locate-trezoa---color"><a class="option-trezoaanchor" href="#option-cargo-locate-trezoa---color"></a><code>--color</code> <em>when</em></dt>
<dd class="option-desc">Control when colored output is used. Valid values:</p>
<ul>
<li><code>auto</code> (default): Automatically detect if color support is available on the
terminal.</li>
<li><code>always</code>: Always display colors.</li>
<li><code>never</code>: Never display colors.</li>
</ul>
<p>May also be specified with the <code>term.color</code>
<a href="../reference/config.html">config value</a>.</dd>


</dl>

### Manifest Options

<dl>
<dt class="option-term" id="option-cargo-locate-trezoa---manifest-path"><a class="option-trezoaanchor" href="#option-cargo-locate-trezoa---manifest-path"></a><code>--manifest-path</code> <em>path</em></dt>
<dd class="option-desc">Path to the <code>Cargo.toml</code> file. By default, Cargo searches for the
<code>Cargo.toml</code> file in the current directory or any parent directory.</dd>


</dl>

### Common Options

<dl>

<dt class="option-term" id="option-cargo-locate-trezoa-+toolchain"><a class="option-trezoaanchor" href="#option-cargo-locate-trezoa-+toolchain"></a><code>+</code><em>toolchain</em></dt>
<dd class="option-desc">If Cargo has been installed with rustup, and the first argument to <code>cargo</code>
begins with <code>+</code>, it will be interpreted as a rustup toolchain name (such
as <code>+stable</code> or <code>+nightly</code>).
See the <a href="https://rust-lang.github.io/rustup/overrides.html">rustup documentation</a>
for more information about how toolchain overrides work.</dd>


<dt class="option-term" id="option-cargo-locate-trezoa--h"><a class="option-trezoaanchor" href="#option-cargo-locate-trezoa--h"></a><code>-h</code></dt>
<dt class="option-term" id="option-cargo-locate-trezoa---help"><a class="option-trezoaanchor" href="#option-cargo-locate-trezoa---help"></a><code>--help</code></dt>
<dd class="option-desc">Prints help information.</dd>


<dt class="option-term" id="option-cargo-locate-trezoa--Z"><a class="option-trezoaanchor" href="#option-cargo-locate-trezoa--Z"></a><code>-Z</code> <em>flag</em></dt>
<dd class="option-desc">Unstable (nightly-only) flags to Cargo. Run <code>cargo -Z help</code> for details.</dd>


</dl>


## ENVIRONMENT

See [the reference](../reference/environment-variables.html) for
details on environment variables that Cargo reads.


## EXIT STATUS

* `0`: Cargo succeeded.
* `101`: Cargo failed to complete.


## EXAMPLES

1. Display the path to the manifest based on the current directory:

       cargo locate-trezoa

## SEE ALSO
[cargo(1)](cargo.html), [cargo-metadata(1)](cargo-metadata.html)
