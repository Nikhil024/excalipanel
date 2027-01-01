// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** All times are in milliseconds since 1970. */
public final class Memory extends Thing {
    /** The objects that it's about. Without any it's about all of the landscape. */
    public List<MemoryAbout> about() {
        return readList("about", MemoryAbout.class);
    }

    public Memory about(List<MemoryAbout> value) {
        put("about", value);
        return this;
    }

    /** Who or what wrote it. */
    public String author() {
        return read("author", String.class);
    }

    public Memory author(String value) {
        put("author", value);
        return this;
    }

    /** When somebody last said that it's so. */
    public Long confirmed() {
        return read("confirmed", Long.class);
    }

    public Memory confirmed(Long value) {
        put("confirmed", value);
        return this;
    }

    public String confirmedBy() {
        return read("confirmedBy", String.class);
    }

    public Memory confirmedBy(String value) {
        put("confirmedBy", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public Memory created(Long value) {
        put("created", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Memory id(String value) {
        put("id", value);
        return this;
    }

    /** Always written, as whoever reads it elsewhere shouldn't have to know what it is without it. */
    public MemoryKind kind() {
        return read("kind", MemoryKind.class);
    }

    public Memory kind(MemoryKind value) {
        put("kind", value);
        return this;
    }

    /** Whether a program wrote it and not a person. */
    public Boolean program() {
        return read("program", Boolean.class);
    }

    public Memory program(Boolean value) {
        put("program", value);
        return this;
    }

    /** The newer one that took its place. It stays, and says so. */
    public String replacedBy() {
        return read("replacedBy", String.class);
    }

    public Memory replacedBy(String value) {
        put("replacedBy", value);
        return this;
    }

    /** The session of an agent that it comes from. */
    public String session() {
        return read("session", String.class);
    }

    public Memory session(String value) {
        put("session", value);
        return this;
    }

    /** Markdown. `[[Order service]]` names an object, another memory, a decision and so on, also one that isn't there yet. */
    public String text() {
        return read("text", String.class);
    }

    public Memory text(String value) {
        put("text", value);
        return this;
    }

    /** How often it was said again after the first time. */
    public Long times() {
        return read("times", Long.class);
    }

    public Memory times(Long value) {
        put("times", value);
        return this;
    }

    public String title() {
        return read("title", String.class);
    }

    public Memory title(String value) {
        put("title", value);
        return this;
    }

    /** When something about it was last changed. */
    public Long updated() {
        return read("updated", Long.class);
    }

    public Memory updated(Long value) {
        put("updated", value);
        return this;
    }
}
