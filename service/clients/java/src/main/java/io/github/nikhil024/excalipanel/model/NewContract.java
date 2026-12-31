// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewContract extends Thing {
    /** The objects that use it. */
    public List<String> consumers() {
        return readList("consumers", String.class);
    }

    public NewContract consumers(List<String> value) {
        put("consumers", value);
        return this;
    }

    /** Markdown. */
    public String description() {
        return read("description", String.class);
    }

    public NewContract description(String value) {
        put("description", value);
        return this;
    }

    /** Made by the server if there's none. */
    public String id() {
        return read("id", String.class);
    }

    public NewContract id(String value) {
        put("id", value);
        return this;
    }

    public ContractKind kind() {
        return read("kind", ContractKind.class);
    }

    public NewContract kind(ContractKind value) {
        put("kind", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewContract name(String value) {
        put("name", value);
        return this;
    }

    /** The objects that offer it. */
    public List<String> providers() {
        return readList("providers", String.class);
    }

    public NewContract providers(List<String> value) {
        put("providers", value);
        return this;
    }

    public List<Address> servers() {
        return readList("servers", Address.class);
    }

    public NewContract servers(List<Address> value) {
        put("servers", value);
        return this;
    }

    /** The contract itself, 1 MB at most. */
    public String text() {
        return read("text", String.class);
    }

    public NewContract text(String value) {
        put("text", value);
        return this;
    }

    /** The page where it can be looked at. */
    public String url() {
        return read("url", String.class);
    }

    public NewContract url(String value) {
        put("url", value);
        return this;
    }

    public String version() {
        return read("version", String.class);
    }

    public NewContract version(String value) {
        put("version", value);
        return this;
    }
}
