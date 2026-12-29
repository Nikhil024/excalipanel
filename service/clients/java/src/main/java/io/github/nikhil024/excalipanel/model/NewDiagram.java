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

    /** What it looks into: a domain, a system, or an app or store. The level follows from that. */
    public String scope() {
        return read("scope", String.class);
    }

    public NewDiagram scope(String value) {
        put("scope", value);
        return this;
    }
}
