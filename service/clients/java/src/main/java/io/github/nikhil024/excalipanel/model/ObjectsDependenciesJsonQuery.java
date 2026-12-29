// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What objects.dependenciesJson can be asked with. */
public final class ObjectsDependenciesJsonQuery extends Thing {
    public String diagram() {
        return read("diagram", String.class);
    }

    public ObjectsDependenciesJsonQuery diagram(String value) {
        put("diagram", value);
        return this;
    }

    public String domain() {
        return read("domain", String.class);
    }

    public ObjectsDependenciesJsonQuery domain(String value) {
        put("domain", value);
        return this;
    }

    public String flow() {
        return read("flow", String.class);
    }

    public ObjectsDependenciesJsonQuery flow(String value) {
        put("flow", value);
        return this;
    }

    public String object() {
        return read("object", String.class);
    }

    public ObjectsDependenciesJsonQuery object(String value) {
        put("object", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public ObjectsDependenciesJsonQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public ObjectsDependenciesJsonQuery version(String value) {
        put("version", value);
        return this;
    }
}
