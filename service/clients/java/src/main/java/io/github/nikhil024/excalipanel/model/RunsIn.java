// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class RunsIn extends Thing {
    public String environment() {
        return read("environment", String.class);
    }

    public RunsIn environment(String value) {
        put("environment", value);
        return this;
    }

    /** The instances of it, or of what it's in. */
    public List<String> instances() {
        return readList("instances", String.class);
    }

    public RunsIn instances(List<String> value) {
        put("instances", value);
        return this;
    }

    public Running state() {
        return read("state", Running.class);
    }

    public RunsIn state(Running value) {
        put("state", value);
        return this;
    }
}
