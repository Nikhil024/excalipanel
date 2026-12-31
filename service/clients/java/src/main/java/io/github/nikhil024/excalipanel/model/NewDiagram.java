// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewDiagram extends Thing {
    /** What's on it from the beginning. */
    public ContentFields content() {
        return read("content", ContentFields.class);
    }

    public NewDiagram content(ContentFields value) {
        put("content", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public NewDiagram description(String value) {
        put("description", value);
        return this;
    }

    /** What a deployment diagram shows. No other diagram has it. */
    public String environment() {
        return read("environment", String.class);
    }

    public NewDiagram environment(String value) {
        put("environment", value);
        return this;
    }

    /** Whether all is put on it that belongs there, arranged. For a deployment diagram that's what runs in its environment. */
    public Boolean fill() {
        return read("fill", Boolean.class);
    }

    public NewDiagram fill(Boolean value) {
        put("fill", value);
        return this;
    }

    public String group() {
        return read("group", String.class);
    }

    public NewDiagram group(String value) {
        put("group", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public NewDiagram id(String value) {
        put("id", value);
        return this;
    }

    /** Where the key is to be, for one with a key. */
    public KeyPlace key() {
        return read("key", KeyPlace.class);
    }

    public NewDiagram key(KeyPlace value) {
        put("key", value);
        return this;
    }

    /** Needed for `deployment`, and for `code` right in an app or a store. */
    public Level level() {
        return read("level", Level.class);
    }

    public NewDiagram level(Level value) {
        put("level", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewDiagram name(String value) {
        put("name", value);
        return this;
    }

    /** Without it it's the last one of its scope. */
    public Double order() {
        return read("order", Double.class);
    }

    public NewDiagram order(Double value) {
        put("order", value);
        return this;
    }

    /** What it looks into: a domain, a system, an app or store, or a component. The level follows from that, unless it's said. For a landscape diagram it's the id of the landscape. */
    public String scope() {
        return read("scope", String.class);
    }

    public NewDiagram scope(String value) {
        put("scope", value);
        return this;
    }
}
