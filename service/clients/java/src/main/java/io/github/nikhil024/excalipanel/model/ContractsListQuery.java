// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What contracts.list can be asked with. */
public final class ContractsListQuery extends Thing {
    /** An object that offers or uses it. */
    public String object() {
        return read("object", String.class);
    }

    public ContractsListQuery object(String value) {
        put("object", value);
        return this;
    }

    /** Words in its name, its version, its description or the names of those that offer or use it. */
    public String text() {
        return read("text", String.class);
    }

    public ContractsListQuery text(String value) {
        put("text", value);
        return this;
    }

    public ContractKind type() {
        return read("type", ContractKind.class);
    }

    public ContractsListQuery type(ContractKind value) {
        put("type", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public ContractsListQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public ContractsListQuery version(String value) {
        put("version", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public ContractsListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public ContractsListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
