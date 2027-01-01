// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A memory as it's said. */
public final class NewMemory extends Thing {
    /** The objects that it's about: ids or names. Say what something is in if several have its name, as in `Shop / Web`. Without any it's about all of the landscape. */
    public List<String> about() {
        return readList("about", String.class);
    }

    public NewMemory about(List<String> value) {
        put("about", value);
        return this;
    }

    /** Whether to add it although there are some like it. */
    public Boolean anyway() {
        return read("anyway", Boolean.class);
    }

    public NewMemory anyway(Boolean value) {
        put("anyway", value);
        return this;
    }

    /** Up to 64 letters, digits, - and _. With one of your own, asking again does nothing twice. */
    public String id() {
        return read("id", String.class);
    }

    public NewMemory id(String value) {
        put("id", value);
        return this;
    }

    /** Without it, it's a note. */
    public MemoryKind kind() {
        return read("kind", MemoryKind.class);
    }

    public NewMemory kind(MemoryKind value) {
        put("kind", value);
        return this;
    }

    /** The id of an older one that this one takes the place of. That one stays, and says so. Without `about` and `kind` it has those of the older one. */
    public String replaces() {
        return read("replaces", String.class);
    }

    public NewMemory replaces(String value) {
        put("replaces", value);
        return this;
    }

    /** The session of yours that it comes from. */
    public String session() {
        return read("session", String.class);
    }

    public NewMemory session(String value) {
        put("session", value);
        return this;
    }

    /** Markdown. `[[Order service]]` names an object, another memory or a decision, also one that isn't there yet. */
    public String text() {
        return read("text", String.class);
    }

    public NewMemory text(String value) {
        put("text", value);
        return this;
    }

    /** What it says, in one sentence. */
    public String title() {
        return read("title", String.class);
    }

    public NewMemory title(String value) {
        put("title", value);
        return this;
    }
}
