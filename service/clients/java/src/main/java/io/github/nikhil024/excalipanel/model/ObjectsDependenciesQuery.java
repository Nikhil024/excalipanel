// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What objects.dependencies can be asked with. */
public final class ObjectsDependenciesQuery extends Thing {
    /** Without it both. What goes both ways, or has no direction, is in either. */
    public DependencyDirection direction() {
        return read("direction", DependencyDirection.class);
    }

    public ObjectsDependenciesQuery direction(DependencyDirection value) {
        put("direction", value);
        return this;
    }

    /** `false` leaves out what only something in the object is connected with. */
    public Boolean inside() {
        return read("inside", Boolean.class);
    }

    public ObjectsDependenciesQuery inside(Boolean value) {
        put("inside", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public ObjectsDependenciesQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public ObjectsDependenciesQuery version(String value) {
        put("version", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public ObjectsDependenciesQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public ObjectsDependenciesQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
