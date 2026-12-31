// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that can run, and where it does. */
public final class Deployment extends Thing {
    /** For each environment, in their order. */
    public List<RunsIn> environments() {
        return readList("environments", RunsIn.class);
    }

    public Deployment environments(List<RunsIn> value) {
        put("environments", value);
        return this;
    }

    public ObjectKind kind() {
        return read("kind", ObjectKind.class);
    }

    public Deployment kind(ObjectKind value) {
        put("kind", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Deployment name(String value) {
        put("name", value);
        return this;
    }

    public String object() {
        return read("object", String.class);
    }

    public Deployment object(String value) {
        put("object", value);
        return this;
    }
}
