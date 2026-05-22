# Serverless Rust - AWS Lambda User Management API

A production-ready Rust-based AWS Lambda function that implements a RESTful API for user management using DynamoDB as the database.

## Project Overview

This project demonstrates:
- Building serverless REST APIs with Rust
- AWS Lambda functions using `lambda_http` runtime
- DynamoDB integration for data persistence
- Proper error handling and logging
- Local development and AWS deployment

---

## Prerequisites

### Required Software
- **Rust** (1.70+): [Install Rust](https://www.rust-lang.org/tools/install)
- **Cargo Lambda**: AWS Lambda build and deploy tool
  ```bash
  pip install cargo-lambda
  ```
- **AWS CLI** (v2): [Install AWS CLI](https://aws.amazon.com/cli/)
- **AWS Account**: With permissions to create Lambda functions, API Gateway, and DynamoDB tables

### AWS Permissions Required
Your AWS IAM user needs these permissions:
- `lambda:CreateFunction`, `lambda:UpdateFunctionCode`
- `apigateway:*` (for API Gateway)
- `dynamodb:CreateTable`, `dynamodb:PutItem`, `dynamodb:GetItem`, `dynamodb:Scan`, `dynamodb:UpdateItem`, `dynamodb:DeleteItem`
- `iam:CreateRole`, `iam:AttachRolePolicy`

---

## Local Setup

### Step 1: Clone/Setup the Project
```bash
cd ~/Rust-Projects/serverless-rust
```

### Step 2: Install Dependencies
```bash
cargo build
```

### Step 3: Setup AWS Credentials (Local)
Configure AWS credentials on your machine:
```bash
aws configure
```
You'll be prompted for:
- AWS Access Key ID
- AWS Secret Access Key
- Default region (e.g., `us-east-1`)
- Default output format (press Enter to skip)

### Step 4: Create Local DynamoDB (Optional)
For local testing without AWS, use DynamoDB Local:
```bash
# Install DynamoDB Local
docker pull amazon/dynamodb-local

# Run in background
docker run -d -p 8000:8000 amazon/dynamodb-local
```

---

## Running Locally

### Option A: Using Cargo Lambda (Recommended)

**Start the local Lambda server:**
```bash
cargo lambda watch
```

The server will start at `http://localhost:9000` and auto-reload on code changes.

**In another terminal, test the APIs:**

#### Health Check
```bash
curl -X GET http://localhost:9000/health
```

#### Create User
```bash
curl -X POST http://localhost:9000/users \
  -H "Content-Type: application/json" \
  -d '{
    "name":"John Doe",
    "email":"john@example.com"
  }'
```

#### List All Users
```bash
curl -X GET http://localhost:9000/users
```

#### Get Specific User
```bash
curl -X GET http://localhost:9000/users/USER_ID
```

#### Update User
```bash
curl -X PUT http://localhost:9000/users/USER_ID \
  -H "Content-Type: application/json" \
  -d '{
    "name":"Jane Doe",
    "email":"jane@example.com"
  }'
```

#### Delete User
```bash
curl -X DELETE http://localhost:9000/users/USER_ID
```

### Option B: Running Unit Tests
```bash
cargo test
```

---

## API Endpoints Reference

| Method | Endpoint | Description | Payload |
|--------|----------|-------------|---------|
| GET | `/health` | Health check | - |
| POST | `/users` | Create user | `{"name":"string","email":"string"}` |
| GET | `/users` | List all users | - |
| GET | `/users/{id}` | Get user by ID | - |
| PUT | `/users/{id}` | Update user | `{"name":"string","email":"string"}` |
| DELETE | `/users/{id}` | Delete user | - |

---

## Deployment to AWS

### Step 1: Build for Production
```bash
cargo lambda build --release
```

This creates an optimized binary for AWS Lambda.

### Step 2: Create DynamoDB Table (if not exists)

#### Using AWS Console:
1. Go to AWS Console → DynamoDB
2. Click "Create Table"
3. Table Name: `users`
4. Partition Key: `id` (String)
5. Click "Create"

#### Using AWS CLI:
```bash
aws dynamodb create-table \
  --table-name users \
  --attribute-definitions AttributeName=id,AttributeType=S \
  --key-schema AttributeName=id,KeyType=HASH \
  --billing-mode PAY_PER_REQUEST \
  --region us-east-1
```

### Step 3: Deploy Lambda Function
```bash
cargo lambda deploy --release
```

The tool will:
- Create an IAM role for the Lambda function
- Upload the built binary to AWS
- Create the Lambda function

### Step 4: Create API Gateway (if not exists)

#### Using AWS Console:
1. Go to API Gateway → Create API
2. Choose "REST API"
3. Create resource `/serverless-rust`
4. Create resource `/users` under `/serverless-rust`
5. Create POST method and point to your Lambda
6. Create GET method and point to your Lambda
7. Create resource `/users/{id}` with GET, PUT, DELETE methods
8. Deploy to `default` stage

#### Using AWS CLI (or see AWS Console docs for detailed steps)

### Step 5: Grant DynamoDB Permissions to Lambda

1. Go to AWS Console → IAM → Roles
2. Find the role created for your Lambda (named like `<function-name>-role`)
3. Click "Add Inline Policy"
4. Choose JSON editor and paste:

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Action": [
        "dynamodb:PutItem",
        "dynamodb:GetItem",
        "dynamodb:DeleteItem",
        "dynamodb:UpdateItem",
        "dynamodb:Scan"
      ],
      "Resource": "arn:aws:dynamodb:us-east-1:YOUR_ACCOUNT_ID:table/users"
    }
  ]
}
```

Replace `YOUR_ACCOUNT_ID` with your AWS Account ID.

5. Click "Create Policy"

### Step 6: Test Deployed API

Get your API Gateway URL from AWS Console (API Gateway → Stages → default)

```bash
curl -X POST https://YOUR_API_ID.execute-api.us-east-1.amazonaws.com/default/serverless-rust/users \
  -H "Content-Type: application/json" \
  -d '{
    "name":"Test User",
    "email":"test@example.com"
  }'
```

---

## Troubleshooting

### Error: "Missing Authentication Token"
**Cause**: API Gateway requires authentication but isn't configured  
**Solution**: 
1. Go to API Gateway → Method Request
2. Set Authorization to `NONE`
3. Redeploy the API

### Error: "DynamoDB Error" or "Failed to create user"
**Cause**: Lambda doesn't have DynamoDB permissions  
**Solution**: 
1. Check IAM role permissions (see Step 5 above)
2. Verify DynamoDB table exists in correct region
3. Check CloudWatch Logs for detailed error

### Error: "Not Found"
**Cause**: API path doesn't match Lambda route  
**Solution**: Ensure curl path matches configured route (`/serverless-rust/users`)

### Local Testing Returns Empty Response
**Cause**: Using local AWS credentials without actual DynamoDB  
**Solution**: Either set up DynamoDB Local or use real AWS account

---

## Project Structure

```
serverless-rust/
├── src/
│   ├── main.rs           # Main Lambda handler and API routes
│   ├── http_handler.rs   # HTTP request handling
│   └── models/
│       ├── mod.rs
│       └── user.rs       # User data model
├── Cargo.toml            # Project dependencies
├── Cargo.lock
└── README.md
```

---

## Development Tips

### Enable Debug Logging
To see more detailed logs during development:
```bash
RUST_LOG=debug cargo lambda watch
```

### View CloudWatch Logs (Deployed)
```bash
aws logs tail /aws/lambda/serverless-rust --follow
```

### Update Code After Deployment
```bash
cargo lambda build --release
cargo lambda update
```

---

## Production Considerations

- [ ] Enable CloudWatch logging and monitoring
- [ ] Set up DynamoDB autoscaling for production traffic
- [ ] Add request/response validation
- [ ] Implement API authentication (API Keys, OAuth)
- [ ] Add CORS headers if needed
- [ ] Set up proper error handling and alerting
- [ ] Consider using AWS SAM or Serverless Framework for Infrastructure as Code

---

## Useful Commands Reference

```bash
# Local Development
cargo lambda watch              # Start local server
cargo test                      # Run tests

# Building & Deployment
cargo lambda build --release    # Build for production
cargo lambda deploy --release   # Deploy to AWS
cargo lambda update             # Update deployed function

# Debugging
RUST_LOG=debug cargo lambda watch
aws logs tail /aws/lambda/serverless-rust --follow
```

---

## Support & Resources

- [Cargo Lambda Documentation](https://www.cargo-lambda.info/)
- [AWS Lambda Rust Runtime](https://github.com/awslabs/aws-lambda-rust-runtime)
- [AWS SDK for Rust](https://github.com/awslabs/aws-sdk-rust)
- [DynamoDB Documentation](https://docs.aws.amazon.com/dynamodb/)

Read more about invoking the function in [the Cargo Lambda documentation for the `invoke` command](https://www.cargo-lambda.info/commands/invoke.html).

## Deploying

To deploy the project, run `cargo lambda deploy`. This will create an IAM role and a Lambda function in your AWS account.

Read more about deploying your lambda function in [the Cargo Lambda documentation](https://www.cargo-lambda.info/commands/deploy.html).
