// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class ContractFields extends Thing {
    public List<String> consumers() {
        return readList("consumers", String.class);
    }

    public ContractFields consumers(List<String> value) {
        put("consumers", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public ContractFields description(String value) {
        put("description", value);
        return this;
    }

    public ContractKind kind() {
        return read("kind", ContractKind.class);
    }

    public ContractFields kind(ContractKind value) {
        put("kind", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public ContractFields name(String value) {
        put("name", value);
        return this;
    }

    public List<String> providers() {
        return readList("providers", String.class);
    }

    public ContractFields providers(List<String> value) {
        put("providers", value);
        return this;
    }

    public List<Address> servers() {
        return readList("servers", Address.class);
    }

    public ContractFields servers(List<Address> value) {
        put("servers", value);
        return this;
    }

    public String text() {
        return read("text", String.class);
    }

    public ContractFields text(String value) {
        put("text", value);
        return this;
    }

    public String url() {
        return read("url", String.class);
    }

    public ContractFields url(String value) {
        put("url", value);
        return this;
    }

    public String version() {
        return read("version", String.class);
    }

    public ContractFields version(String value) {
        put("version", value);
        return this;
    }
}
