// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class DiagramFields extends Thing {
    public String description() {
        return read("description", String.class);
    }

    public DiagramFields description(String value) {
        put("description", value);
        return this;
    }

    public String environment() {
        return read("environment", String.class);
    }

    public DiagramFields environment(String value) {
        put("environment", value);
        return this;
    }

    public String group() {
        return read("group", String.class);
    }

    public DiagramFields group(String value) {
        put("group", value);
        return this;
    }

    /** Where the key is. `null` takes it off. */
    public KeyPlace key() {
        return read("key", KeyPlace.class);
    }

    public DiagramFields key(KeyPlace value) {
        put("key", value);
        return this;
    }

    /** Which diagram an object on it leads to, by the id of the object. */
    public Map<String, String> landings() {
        return readMap("landings", String.class);
    }

    public DiagramFields landings(Map<String, String> value) {
        put("landings", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public DiagramFields name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public DiagramFields order(Double value) {
        put("order", value);
        return this;
    }

    /** Another object or domain to look into. Everything on it has to fit there. */
    public String scope() {
        return read("scope", String.class);
    }

    public DiagramFields scope(String value) {
        put("scope", value);
        return this;
    }
}
