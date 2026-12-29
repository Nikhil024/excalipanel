// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that an object is connected with, as it's seen from there. */
public final class Dependency extends Thing {
    public Connection connection() {
        return read("connection", Connection.class);
    }

    public Dependency connection(Connection value) {
        put("connection", value);
        return this;
    }

    public Boolean incoming() {
        return read("incoming", Boolean.class);
    }

    public Dependency incoming(Boolean value) {
        put("incoming", value);
        return this;
    }

    /** What in the object has the connection, if it isn't the object itself. */
    public String inside() {
        return read("inside", String.class);
    }

    public Dependency inside(String value) {
        put("inside", value);
        return this;
    }

    public ObjectKind kind() {
        return read("kind", ObjectKind.class);
    }

    public Dependency kind(ObjectKind value) {
        put("kind", value);
        return this;
    }

    /** What that's called. */
    public String name() {
        return read("name", String.class);
    }

    public Dependency name(String value) {
        put("name", value);
        return this;
    }

    /** The other end. */
    public String object() {
        return read("object", String.class);
    }

    public Dependency object(String value) {
        put("object", value);
        return this;
    }

    public Boolean outgoing() {
        return read("outgoing", Boolean.class);
    }

    public Dependency outgoing(Boolean value) {
        put("outgoing", value);
        return this;
    }
}
